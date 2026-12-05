//! HTTP client shared by all source adapters.

use crate::model::Headers;
use anyhow::{bail, Context, Result};
use std::time::Duration;

#[derive(Clone)]
pub struct HttpClient {
    client: reqwest::Client,
    pub ua: String,
}

impl HttpClient {
    pub fn new(ua: &str) -> Result<Self> {
        Self::with_options(ua, "", 25)
    }

    pub fn with_options(ua: &str, proxy: &str, timeout_secs: u64) -> Result<Self> {
        let timeout = timeout_secs.clamp(5, 120);
        let mut builder = reqwest::Client::builder()
            .user_agent(ua)
            .timeout(Duration::from_secs(timeout))
            .connect_timeout(Duration::from_secs(timeout.min(15)))
            .redirect(reqwest::redirect::Policy::limited(10));
        let proxy = proxy.trim();
        if !proxy.is_empty() {
            builder = builder.proxy(
                reqwest::Proxy::all(proxy)
                    .with_context(|| format!("HTTP 代理地址无效: {}", proxy))?,
            );
        }
        let client = builder.build().context("创建 HTTP 客户端失败")?;
        Ok(Self {
            client,
            ua: ua.to_string(),
        })
    }

    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }

    pub fn with_ua(&self, ua: &str) -> Self {
        let mut next = self.clone();
        next.ua = ua.to_string();
        next
    }

    async fn send(&self, url: &str, headers: &Headers) -> Result<reqwest::Response> {
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            bail!("不支持的地址: {}", url);
        }
        let mut req = self.client.get(url);
        for (k, v) in headers {
            if k.eq_ignore_ascii_case("user-agent") || k.eq_ignore_ascii_case("host") {
                continue;
            }
            if !k.is_empty() && !v.is_empty() {
                req = req.header(k, v);
            }
        }
        let resp = req
            .send()
            .await
            .with_context(|| format!("请求失败: {}", url))?;
        let status = resp.status();
        if status.as_u16() >= 400 {
            bail!("HTTP {} {}", status.as_u16(), url);
        }
        Ok(resp)
    }

    pub async fn get_text(&self, url: &str, headers: &Headers) -> Result<String> {
        let resp = self.send(url, headers).await?;
        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let bytes = resp.bytes().await.context("读取响应失败")?;
        Ok(decode_body(&bytes, &content_type))
    }

    pub async fn get_json<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        headers: &Headers,
    ) -> Result<T> {
        let text = self.get_text(url, headers).await?;
        let value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .with_context(|| format!("JSON 解析失败: {}", truncate(&text, 160)))?;
        Ok(value)
    }

    pub async fn get_bytes(&self, url: &str, headers: &Headers) -> Result<(Vec<u8>, String)> {
        let resp = self.send(url, headers).await?;
        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let bytes = resp.bytes().await.context("读取响应失败")?.to_vec();
        Ok((bytes, content_type))
    }

    pub async fn post_text(&self, url: &str, headers: &Headers, body: &str) -> Result<String> {
        let mut req = self
            .client
            .post(url)
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(body.to_string());
        for (k, v) in headers {
            if k.eq_ignore_ascii_case("user-agent") || k.eq_ignore_ascii_case("host") {
                continue;
            }
            if !k.is_empty() && !v.is_empty() {
                req = req.header(k, v);
            }
        }
        let resp = req.send().await.context("请求失败")?;
        if !resp.status().is_success() {
            bail!("HTTP {}", resp.status().as_u16());
        }
        let bytes = resp.bytes().await?;
        Ok(decode_body(&bytes, ""))
    }
}

fn decode_body(bytes: &[u8], content_type: &str) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    let lower = content_type.to_ascii_lowercase();
    let charset = lower
        .split("charset=")
        .nth(1)
        .map(|s| s.trim_matches(['"', ' ', ';']).to_string());

    if let Some(cs) = charset {
        if let Some(enc) = encoding_rs::Encoding::for_label(cs.as_bytes()) {
            let (text, _, _) = enc.decode(bytes);
            return text.into_owned();
        }
    }
    if let Some((enc, bom_len)) = encoding_rs::Encoding::for_bom(bytes) {
        let (text, _, _) = enc.decode(&bytes[bom_len..]);
        return text.into_owned();
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => {
            // Chinese CMS sites are often GBK/GB18030 without a charset header.
            let (text, _, had_errors) = encoding_rs::GBK.decode(bytes);
            if !had_errors {
                text.into_owned()
            } else {
                String::from_utf8_lossy(bytes).into_owned()
            }
        }
    }
}

pub fn truncate(text: &str, max: usize) -> String {
    let mut out: String = text.chars().take(max).collect();
    if text.chars().count() > max {
        out.push('…');
    }
    out
}

/// Append query parameters to a URL that may already contain a query string.
pub fn with_params(base: &str, params: &[(&str, &str)]) -> String {
    let mut url = base.trim().to_string();
    let mut first = !url.contains('?');
    for (k, v) in params {
        if k.is_empty() {
            continue;
        }
        url.push(if first { '?' } else { '&' });
        first = false;
        url.push_str(&encode(k));
        url.push('=');
        url.push_str(&encode(v));
    }
    url
}

pub fn encode(value: &str) -> String {
    urlencoding::encode(value).into_owned()
}

/// Build the standard CMS API request URL for a site.
pub fn api_url(api: &str, params: &[(&str, &str)]) -> String {
    with_params(api, params)
}
