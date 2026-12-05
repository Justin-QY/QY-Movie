//! TVBox / catvod CMS 数据源适配层。
//!
//! 支持三类 HTTP 接口：
//! - `type 0`：XML CMS（`<rss><class>…</class><list>…</list></rss>`）
//! - `type 1`：JSON CMS
//! - `type 4`：带 `filters` / `extend` 的扩展 JSON CMS
//!
//! `type 3` 的 spider 源依赖 Android jar，桌面端不实现，调用方应提示不支持。
//!
//! 这里的解析逻辑刻意做得比较宽松：真实世界的 TVBox 源经常出现字段缺失、
//! 数字/字符串混用、XML 里裸 `&`、接口返回 HTML 错误页等情况。

use crate::model::{
    Category, Episode, FilterGroup, Headers, Parse, PlayFlag, PlayTarget, Site, Vod, VodPage,
};
use crate::net::{api_url, encode, truncate, HttpClient};
use crate::util::{clean_text, is_media_url, now_ts, resolve_url};
use anyhow::{anyhow, bail, Context, Result};
use base64::Engine as _;
use serde_json::{Map, Value};
use std::collections::HashMap;

pub struct SourceClient {
    pub http: HttpClient,
}

impl SourceClient {
    pub fn new(http: HttpClient) -> Self {
        Self { http }
    }

    /// 首页：返回分类与接口根地址自带的推荐列表。
    pub async fn sort(&self, site: &Site) -> Result<(Vec<Category>, Vec<Vod>)> {
        ensure_supported(site)?;
        let headers = site_headers(site);

        let text = match site.kind {
            0 | 1 => self.http.get_text(&site.api, &headers).await?,
            4 => {
                // type 4 首页需要带上 filter=true 才会返回 filters。
                let mut params: Vec<(String, String)> =
                    vec![("filter".to_string(), "true".to_string())];
                let extend = self.fetch_extend(site).await;
                if !extend.is_empty() {
                    params.push(("extend".to_string(), extend));
                }
                let url = build_url(&site.api, &params);
                self.http.get_text(&url, &headers).await?
            }
            _ => bail!("[{}] 不支持的源类型：type {}", site.name, site.kind),
        };

        if site.kind == 0 {
            parse_xml_home(site, &text)
        } else {
            let root = parse_json_value(&text)?;
            let categories = parse_json_categories(&root);
            let mut items: Vec<Vod> = json_items(&root)
                .into_iter()
                .map(|item| json_vod(item, site))
                .collect();
            self.enrich_pics(site, &mut items).await;
            Ok((categories, items))
        }
    }

    /// 分类列表页。
    pub async fn list(&self, site: &Site, category: &Category, page: i64) -> Result<VodPage> {
        ensure_supported(site)?;
        let headers = site_headers(site);
        let selected = selected_object(category);
        let page = page.max(1);

        let mut params: Vec<(String, String)> = Vec::new();
        match site.kind {
            0 => params.push(("ac".to_string(), "videolist".to_string())),
            1 => params.push(("ac".to_string(), "detail".to_string())),
            4 => {
                params.push(("ac".to_string(), "detail".to_string()));
                params.push(("filter".to_string(), "true".to_string()));
            }
            _ => bail!("[{}] 不支持的源类型：type {}", site.name, site.kind),
        }
        if !category.id.trim().is_empty() {
            params.push(("t".to_string(), category.id.trim().to_string()));
        }
        params.push(("pg".to_string(), page.to_string()));

        if site.kind == 4 {
            // type 4 用 base64 后的过滤条件作为 ext 参数。
            let json = Value::Object(selected.clone()).to_string();
            params.push((
                "ext".to_string(),
                base64::engine::general_purpose::STANDARD.encode(json.as_bytes()),
            ));
            let extend = self.fetch_extend(site).await;
            if !extend.is_empty() {
                params.push(("extend".to_string(), extend));
            }
        } else if !selected.is_empty() {
            // type 0/1：过滤值同时展开成同名参数，并附带 f=<JSON>。
            for (key, value) in &selected {
                if let Some(value) = value.as_str() {
                    if !key.is_empty() && !value.is_empty() {
                        params.push((key.clone(), value.to_string()));
                    }
                }
            }
            params.push(("f".to_string(), Value::Object(selected).to_string()));
        }

        let url = build_url(&site.api, &params);
        let text = self.http.get_text(&url, &headers).await?;

        if site.kind == 0 {
            parse_xml_list(site, &text, page)
        } else {
            let root = parse_json_value(&text)?;
            let mut items: Vec<Vod> = json_items(&root)
                .into_iter()
                .map(|item| json_vod(item, site))
                .collect();
            self.enrich_pics(site, &mut items).await;
            Ok(json_page(&root, page, items))
        }
    }

    /// JSON CMS 的首页/列表接口常只返回极简字段（没有封面）。
    /// 用一次 `ac=detail&ids=a,b,c` 批量补齐，避免整页都是占位图。
    pub async fn enrich_pics(&self, site: &Site, items: &mut [Vod]) {
        let headers = site_headers(site);
        let missing: Vec<String> = items
            .iter()
            .filter(|v| v.pic.trim().is_empty())
            .map(|v| v.id.clone())
            .filter(|id| !id.trim().is_empty())
            .take(50)
            .collect();
        if missing.is_empty() {
            return;
        }
        let url = build_url(
            &site.api,
            &[
                ("ac".to_string(), "detail".to_string()),
                ("ids".to_string(), missing.join(",")),
            ],
        );
        let Ok(text) = self.http.get_text(&url, &headers).await else {
            return;
        };
        let Ok(root) = parse_json_value(&text) else {
            return;
        };
        let mut pics: HashMap<String, String> = HashMap::new();
        for item in json_items(&root) {
            let vod = json_vod(item, site);
            if !vod.pic.trim().is_empty() {
                pics.insert(vod.id, vod.pic);
            }
        }
        if pics.is_empty() {
            return;
        }
        for vod in items.iter_mut() {
            if vod.pic.trim().is_empty() {
                if let Some(pic) = pics.get(&vod.id) {
                    vod.pic = pic.clone();
                }
            }
        }
    }

    /// 详情（含播放线路与剧集）。接口无数据时返回 `None`。
    pub async fn detail(&self, site: &Site, id: &str) -> Result<Option<Vod>> {
        ensure_supported(site)?;
        let headers = site_headers(site);
        let id = id.trim();
        if id.is_empty() {
            return Ok(None);
        }

        let ac = if site.kind == 0 {
            "videolist"
        } else {
            "detail"
        };
        let mut params: Vec<(String, String)> = vec![
            ("ac".to_string(), ac.to_string()),
            ("ids".to_string(), id.to_string()),
        ];
        if site.kind == 4 {
            let extend = self.fetch_extend(site).await;
            if !extend.is_empty() {
                params.push(("extend".to_string(), extend));
            }
        }
        let url = build_url(&site.api, &params);
        let text = self.http.get_text(&url, &headers).await?;

        if site.kind == 0 {
            parse_xml_detail(site, &text)
        } else {
            let root = parse_json_value(&text)?;
            Ok(json_items(&root)
                .first()
                .copied()
                .map(|item| json_vod(item, site)))
        }
    }

    /// 搜索。首次请求 `?wd=`，响应明显不是 JSON/XML 时再补一次 `ac=…&wd=`。
    pub async fn search(&self, site: &Site, keyword: &str) -> Result<Vec<Vod>> {
        ensure_supported(site)?;
        let keyword = keyword.trim();
        if keyword.is_empty() {
            return Ok(Vec::new());
        }
        let headers = site_headers(site);

        let first_url = build_url(&site.api, &[("wd".to_string(), keyword.to_string())]);
        let first_text = self.http.get_text(&first_url, &headers).await?;
        match parse_vod_text(site, &first_text) {
            Ok(items) => Ok(items),
            Err(first_err) => {
                // 有些 CMS 只接受 ac=videolist / ac=detail 的搜索。
                let ac = if site.kind == 0 {
                    "videolist"
                } else {
                    "detail"
                };
                let retry_url = build_url(
                    &site.api,
                    &[
                        ("ac".to_string(), ac.to_string()),
                        ("wd".to_string(), keyword.to_string()),
                    ],
                );
                let text = self.http.get_text(&retry_url, &headers).await?;
                parse_vod_text(site, &text).map_err(|err| {
                    err.context(format!(
                        "[{}] 搜索「{}」失败，首次响应无效：{}",
                        site.name,
                        keyword,
                        truncate(&format!("{first_err:#}"), 160)
                    ))
                })
            }
        }
    }

    /// 把剧集地址解析成可播放目标。
    pub async fn resolve_play(
        &self,
        site: &Site,
        parses: &[Parse],
        flag: &str,
        episode_url: &str,
    ) -> Result<PlayTarget> {
        let flag = flag.trim();
        let raw = episode_url.trim();
        if raw.is_empty() {
            bail!("[{}] 线路「{}」的剧集地址为空", site.name, flag);
        }

        // 剧集地址自带的 json:/parse: 前缀（少数源会这样写）。
        let mut explicit: Option<Parse> = None;
        let mut prebuilt: Option<String> = None;
        let mut address = raw.to_string();

        if let Some(rest) = raw.strip_prefix("json:") {
            let rest = rest.trim().to_string();
            if rest.is_empty() {
                bail!("[{}] 线路「{}」的 json: 前缀后没有地址", site.name, flag);
            }
            explicit = Some(Parse {
                name: "JSON解析".to_string(),
                kind: 1,
                url: rest.clone(),
                ext: Value::Null,
            });
            // 此时剩余部分通常已经是完整的解析请求地址，不再重复拼接。
            prebuilt = Some(rest.clone());
            address = rest;
        } else if let Some(rest) = raw.strip_prefix("parse:") {
            let (name, target) = split_parse_prefix(rest);
            let parser = parses
                .iter()
                .find(|p| p.name.trim().eq_ignore_ascii_case(&name))
                .cloned()
                .ok_or_else(|| {
                    anyhow!(
                        "[{}] 线路「{}」指定的解析器「{}」不存在",
                        site.name,
                        flag,
                        name
                    )
                })?;
            explicit = Some(parser);
            // 前缀后若还跟了真实地址则使用它，否则交给解析器自行处理。
            address = target.unwrap_or_default();
        }

        // 站点 playUrl 优先于按 flag 自动选择的解析器。
        let mut site_parser: Option<Parse> = None;
        let play_url = site.play_url.trim();
        if let Some(rest) = play_url.strip_prefix("json:") {
            let rest = rest.trim();
            if !rest.is_empty() {
                site_parser = Some(Parse {
                    name: "playUrl".to_string(),
                    kind: 1,
                    url: rest.to_string(),
                    ext: Value::Null,
                });
            }
        } else if let Some(rest) = play_url.strip_prefix("parse:") {
            let name = rest.trim();
            if !name.is_empty() {
                site_parser = parses
                    .iter()
                    .find(|p| p.name.trim().eq_ignore_ascii_case(name))
                    .cloned();
            }
        }

        // 按 flag 兜底选择的解析器；直链也需要合并它的默认请求头。
        let fallback_parser = select_parser(parses, flag);

        // 播放器请求头：站点头 + 当前解析器默认头 + 默认 UA。
        let mut base_headers = site_headers(site);
        if let Some(parser) = explicit
            .as_ref()
            .or(site_parser.as_ref())
            .or(fallback_parser)
        {
            merge_into(&mut base_headers, &parser.header());
        }
        ensure_default_ua(&mut base_headers, &self.http.ua);

        // 直链（含磁力/电驴）直接播放，不再走解析。
        // 注意 json: 前缀后的地址已经是解析接口地址，即使 query 里带 .mp4 也不能当直链。
        if prebuilt.is_none() && is_direct(&address) {
            return Ok(PlayTarget {
                url: address.clone(),
                headers: base_headers,
                page_url: String::new(),
                parse_name: "直链".to_string(),
                is_page: false,
                is_audio_only: is_audio_url(&address),
            });
        }

        let parser = explicit
            .or(site_parser)
            .or_else(|| fallback_parser.cloned());

        // 部分 CMS 会把剧集地址写成 /share/<hash> 播放页，真实 m3u8 内嵌在页面脚本里。
        // 即使配置了通用解析器，也优先尝试直接从播放页取直链。
        if is_share_page(&address) {
            if let Ok(html) = self.http.get_text(&address, &base_headers).await {
                if let Some(media) = extract_media_url(&address, &html) {
                    return Ok(PlayTarget {
                        url: media,
                        headers: base_headers,
                        page_url: String::new(),
                        parse_name: "播放页".to_string(),
                        is_page: false,
                        is_audio_only: false,
                    });
                }
            }
        }

        let Some(parser) = parser else {
            // 没有可用解析器：把原地址交给浏览器，至少不会 panic。
            let page_url = if !address.is_empty() {
                address
            } else {
                raw.to_string()
            };
            return Ok(page_target(page_url, "无解析".to_string(), base_headers));
        };

        match parser.kind {
            1 => {
                self.resolve_with_json_parser(
                    site,
                    &parser,
                    &address,
                    flag,
                    &base_headers,
                    prebuilt.as_deref(),
                )
                .await
            }
            2 => {
                self.resolve_concurrent(site, parses, &address, flag, &base_headers)
                    .await
            }
            0 | 4 => {
                let page_url = build_parser_request(&parser.url, &address);
                if page_url.is_empty() {
                    bail!(
                        "[{}] 线路「{}」的解析器「{}」没有配置地址",
                        site.name,
                        flag,
                        parser.name
                    );
                }
                Ok(page_target(page_url, parser.name.clone(), base_headers))
            }
            _ => {
                // type 3（spider）或未知类型：只能把剧集页交给浏览器。
                let page_url = if !address.is_empty() {
                    address
                } else {
                    parser.url.clone()
                };
                if page_url.is_empty() {
                    bail!("[{}] 线路「{}」没有可用的播放地址", site.name, flag);
                }
                Ok(page_target(page_url, parser.name.clone(), base_headers))
            }
        }
    }

    /// 抓取并压缩 `ext`。非 http 的 ext 原样返回；失败时返回原始 URL。
    pub async fn fetch_extend(&self, site: &Site) -> String {
        let ext = site.ext.trim();
        if ext.is_empty() {
            return String::new();
        }
        if !(ext.starts_with("http://") || ext.starts_with("https://")) {
            return ext.to_string();
        }
        let headers = site_headers(site);
        match self.http.get_text(ext, &headers).await {
            Ok(text) => {
                let text = text.trim_start_matches('\u{feff}').trim();
                if let Ok(value) = serde_json::from_str::<Value>(text) {
                    let compact = value.to_string();
                    // AVBox：extend 过长时保留 URL，避免请求 URL 爆炸。
                    if compact.chars().count() <= 2500 {
                        return compact;
                    }
                }
                ext.to_string()
            }
            Err(_) => ext.to_string(),
        }
    }

    /// kind==1：请求 JSON 解析接口并提取地址。
    async fn resolve_with_json_parser(
        &self,
        site: &Site,
        parser: &Parse,
        address: &str,
        flag: &str,
        base_headers: &Headers,
        prebuilt: Option<&str>,
    ) -> Result<PlayTarget> {
        let parser_url = parser.url.trim();
        if parser_url.is_empty() {
            bail!(
                "[{}] 线路「{}」的解析器「{}」没有配置地址",
                site.name,
                flag,
                parser.name
            );
        }

        let request = match prebuilt {
            Some(url) => url.to_string(),
            None => build_parser_request(parser_url, address),
        };
        let mut request_headers = site_headers(site);
        merge_into(&mut request_headers, &parser.header());

        let text = self
            .http
            .get_text(&request, &request_headers)
            .await
            .with_context(|| {
                format!(
                    "[{}] 线路「{}」请求解析器「{}」失败",
                    site.name, flag, parser.name
                )
            })?;
        let value = parse_json_value(&text).with_context(|| {
            format!(
                "[{}] 线路「{}」的解析器「{}」返回内容无效",
                site.name, flag, parser.name
            )
        })?;

        // 优先取 data 对象里的 url/parse，其次取顶层。
        let data = value.get("data");
        let mut url_text = String::new();
        let mut parse_flag = 0i64;
        match data {
            Some(Value::String(s)) => url_text = s.trim().to_string(),
            Some(Value::Object(_)) => {
                if let Some(d) = data {
                    url_text = as_text(d.get("url").unwrap_or(&Value::Null))
                        .trim()
                        .to_string();
                    parse_flag = as_i64(d.get("parse").unwrap_or(&Value::Null));
                }
            }
            _ => {}
        }
        if url_text.is_empty() {
            url_text = as_text(value.get("url").unwrap_or(&Value::Null))
                .trim()
                .to_string();
        }
        if parse_flag == 0 {
            parse_flag = as_i64(value.get("parse").unwrap_or(&Value::Null));
        }

        let url = normalize_parse_url(&url_text);
        if url.is_empty() {
            bail!(
                "[{}] 线路「{}」的解析器「{}」没有返回播放地址",
                site.name,
                flag,
                parser.name
            );
        }

        let mut headers = base_headers.clone();
        collect_json_headers(&mut headers, &value);
        if let Some(d) = data.filter(|d| d.is_object()) {
            collect_json_headers(&mut headers, d);
        }

        if parse_flag == 1 || !is_direct(&url) {
            // 解析器返回的是网页，交给系统浏览器。
            Ok(PlayTarget {
                url: String::new(),
                headers,
                page_url: url,
                parse_name: parser.name.clone(),
                is_page: true,
                is_audio_only: false,
            })
        } else {
            Ok(PlayTarget {
                url: url.clone(),
                headers,
                page_url: String::new(),
                parse_name: parser.name.clone(),
                is_page: false,
                is_audio_only: is_audio_url(&url),
            })
        }
    }

    /// kind==2：串行尝试所有 kind==1 解析器，首个成功结果即返回。
    async fn resolve_concurrent(
        &self,
        site: &Site,
        parses: &[Parse],
        address: &str,
        flag: &str,
        base_headers: &Headers,
    ) -> Result<PlayTarget> {
        let candidates: Vec<&Parse> = parses
            .iter()
            .filter(|p| p.kind == 1 && !p.url.trim().is_empty())
            .collect();
        let mut errors: Vec<String> = Vec::new();
        for parser in candidates {
            match self
                .resolve_with_json_parser(site, parser, address, flag, base_headers, None)
                .await
            {
                Ok(target) => return Ok(target),
                Err(err) => errors.push(format!("{}: {:#}", parser.name, err)),
            }
        }
        if errors.is_empty() {
            bail!("[{}] 线路「{}」没有可用的 JSON 解析器", site.name, flag);
        }
        bail!(
            "[{}] 线路「{}」并发解析全部失败：{}",
            site.name,
            flag,
            errors.join("; ")
        )
    }
}

// ---------------------------------------------------------------------------
// 通用小工具
// ---------------------------------------------------------------------------

fn ensure_supported(site: &Site) -> Result<()> {
    if site.kind == 3 {
        bail!("[{}] 暂不支持 spider（type 3）类型源", site.name);
    }
    if !matches!(site.kind, 0 | 1 | 4) {
        bail!("[{}] 不支持的源类型：type {}", site.name, site.kind);
    }
    Ok(())
}

fn build_url(base: &str, params: &[(String, String)]) -> String {
    let refs: Vec<(&str, &str)> = params
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    api_url(base, &refs)
}

/// 构造解析请求：支持 `{url}` 占位符；否则按 TVBox 的习惯直接拼接编码后的地址。
fn build_parser_request(base: &str, address: &str) -> String {
    let base = base.trim();
    let encoded = encode(address);
    if base.contains("{url}") {
        base.replace("{url}", &encoded)
    } else {
        format!("{}{}", base, encoded)
    }
}

/// `parse:名称` 后可能还跟着真实地址，例如 `parse:百度$https://…`。
fn split_parse_prefix(rest: &str) -> (String, Option<String>) {
    let rest = rest.trim();
    let position = match (rest.find("http://"), rest.find("https://")) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    if let Some(pos) = position {
        let (name, target) = rest.split_at(pos);
        let name = name
            .trim()
            .trim_end_matches(['$', '|', '#', ',', ';', ':', ' '])
            .trim()
            .to_string();
        (
            if name.is_empty() {
                "解析".to_string()
            } else {
                name
            },
            Some(target.trim().to_string()),
        )
    } else {
        (rest.to_string(), None)
    }
}

fn select_parser<'a>(parses: &'a [Parse], flag: &str) -> Option<&'a Parse> {
    let usable: Vec<&Parse> = parses
        .iter()
        .filter(|p| p.kind != 3 && !p.url.trim().is_empty())
        .collect();

    // 1. 解析器声明的 flag 精确包含当前线路。
    if let Some(parser) = usable
        .iter()
        .find(|p| p.flags().iter().any(|item| item.eq_ignore_ascii_case(flag)))
    {
        return Some(parser);
    }
    // 2. flag 为空的通用解析器。
    if let Some(parser) = usable.iter().find(|p| p.flags().is_empty()) {
        return Some(parser);
    }
    // 3. 第一个可用解析器。
    usable.first().copied()
}

fn page_target(page_url: String, parse_name: String, headers: Headers) -> PlayTarget {
    PlayTarget {
        url: String::new(),
        headers,
        page_url,
        parse_name,
        is_page: true,
        is_audio_only: false,
    }
}

fn is_direct(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("magnet:")
        || lower.starts_with("ed2k:")
        || lower.starts_with("thunder:")
        || is_media_url(url)
}

fn is_audio_url(url: &str) -> bool {
    let path = url
        .split(['?', '#'])
        .next()
        .unwrap_or(url)
        .to_ascii_lowercase();
    [".mp3", ".m4a", ".aac", ".flac", ".wav", ".ogg", ".wma"]
        .iter()
        .any(|ext| path.ends_with(ext))
}

/// `/share/<hash>`、`/player/<id>` 这类播放页，本身不是媒体文件。
fn is_share_page(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    if is_media_url(url) {
        return false;
    }
    lower.contains("/share/") || lower.contains("/player/") || lower.contains("/play/")
}

/// 从播放页 HTML / JS 里抽取第一个 m3u8（或 mp4）地址。
fn extract_media_url(base: &str, text: &str) -> Option<String> {
    for ext in [".m3u8", ".mp4"] {
        let mut search = 0;
        while let Some(pos) = text[search..].find(ext) {
            let idx = search + pos;
            if let Some(qpos) = text[..idx].rfind(|c| c == '"' || c == '\'') {
                let quote = text[qpos..].chars().next()?;
                if let Some(end_rel) = text[idx..].find(quote) {
                    let candidate = &text[qpos + 1..idx + end_rel];
                    if !candidate.contains(' ')
                        && !candidate.contains('<')
                        && !candidate.contains('>')
                        && !candidate.contains('\n')
                    {
                        let url = resolve_url(base, candidate);
                        if url.starts_with("http://") || url.starts_with("https://") {
                            return Some(url);
                        }
                    }
                }
            }
            search = idx + ext.len();
            if search >= text.len() {
                break;
            }
        }
    }
    None
}

fn normalize_parse_url(url: &str) -> String {
    let mut value = url.trim().to_string();
    if let Some(rest) = value.strip_prefix("video://") {
        value = rest.trim().to_string();
    }
    if value.starts_with("//") {
        value = format!("https:{}", value);
    }
    value
}

// ---------------------------------------------------------------------------
// 请求头
// ---------------------------------------------------------------------------

fn site_headers(site: &Site) -> Headers {
    sanitize_headers(&site.header)
}

fn sanitize_headers(headers: &Headers) -> Headers {
    let mut out = Headers::new();
    for (key, value) in headers {
        if !key.trim().is_empty() && !value.trim().is_empty() {
            out.insert(key.clone(), value.clone());
        }
    }
    out
}

fn merge_into(dst: &mut Headers, src: &Headers) {
    for (key, value) in src {
        if !key.trim().is_empty() && !value.trim().is_empty() {
            dst.insert(key.clone(), value.clone());
        }
    }
}

fn ensure_default_ua(headers: &mut Headers, ua: &str) {
    if ua.trim().is_empty() {
        return;
    }
    if !headers
        .keys()
        .any(|key| key.eq_ignore_ascii_case("user-agent"))
    {
        headers.insert("User-Agent".to_string(), ua.to_string());
    }
}

fn collect_json_headers(dst: &mut Headers, value: &Value) {
    for field in ["header", "headers"] {
        if let Some(object) = value.get(field).and_then(|v| v.as_object()) {
            for (key, value) in object {
                let text = as_text(value).trim().to_string();
                if key.trim().is_empty() || text.is_empty() {
                    continue;
                }
                dst.insert(normalize_header_key(key), text);
            }
        }
    }
}

fn normalize_header_key(key: &str) -> String {
    match key.trim().to_ascii_lowercase().as_str() {
        "user-agent" | "useragent" => "User-Agent".to_string(),
        "referer" | "referrer" => "Referer".to_string(),
        "origin" => "Origin".to_string(),
        "cookie" => "Cookie".to_string(),
        _ => key.trim().to_string(),
    }
}

// ---------------------------------------------------------------------------
// 过滤条件
// ---------------------------------------------------------------------------

/// 把 Category 当前选中的过滤值整理成 JSON 对象，空值表示“全部”并被跳过。
fn selected_object(category: &Category) -> Map<String, Value> {
    let mut keys: Vec<String> = category
        .selected
        .iter()
        .filter(|(key, value)| !key.trim().is_empty() && !value.trim().is_empty())
        .map(|(key, _)| key.clone())
        .collect();
    keys.sort();
    let mut map = Map::new();
    for key in keys {
        if let Some(value) = category.selected.get(&key) {
            map.insert(key, Value::String(value.clone()));
        }
    }
    map
}

// ---------------------------------------------------------------------------
// JSON 解析
// ---------------------------------------------------------------------------

/// 清洗并解析 JSON：去 BOM，必要时截取第一个 `{`/`[` 到最后一个 `}`/`]`。
fn parse_json_value(text: &str) -> Result<Value> {
    let cleaned = normalize_json_text(text);
    serde_json::from_str(&cleaned).map_err(|err| {
        anyhow!(
            "JSON 解析失败：{}（响应：{}）",
            err,
            truncate(&cleaned, 200)
        )
    })
}

fn normalize_json_text(text: &str) -> String {
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.starts_with('{') || text.starts_with('[') {
        return text.to_string();
    }
    let object = text.find('{');
    let array = text.find('[');
    let start = match (object, array) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    if let Some(start) = start {
        let open = text.as_bytes().get(start).copied().unwrap_or(b'{');
        let end = if open == b'[' {
            text.rfind(']')
        } else {
            text.rfind('}')
        };
        if let Some(end) = end {
            if end > start {
                return text[start..=end].to_string();
            }
        }
    }
    text.to_string()
}

/// 数字/字符串/布尔统一成字符串；null 与集合返回空串。
fn as_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => String::new(),
        Value::Array(_) | Value::Object(_) => String::new(),
    }
}

fn as_i64(value: &Value) -> i64 {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))
            .unwrap_or(0),
        Value::String(s) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

/// 顶层字段，兼容 `{"data": {…}}` 包裹。
fn field<'a>(root: &'a Value, key: &str) -> Option<&'a Value> {
    root.get(key).filter(|value| !value.is_null()).or_else(|| {
        root.get("data")
            .and_then(|data| data.get(key))
            .filter(|value| !value.is_null())
    })
}

fn json_items(root: &Value) -> Vec<&Value> {
    let list = field(root, "list").or_else(|| root.get("data").filter(|data| data.is_array()));
    list.and_then(|value| value.as_array())
        .map(|array| array.iter().collect())
        .unwrap_or_default()
}

fn json_num(root: &Value, key: &str) -> i64 {
    root.get(key)
        .or_else(|| root.get("data").and_then(|data| data.get(key)))
        .map(as_i64)
        .unwrap_or(0)
}

fn json_field(value: &Value, keys: &[&str]) -> String {
    for key in keys {
        if let Some(field) = value.get(*key) {
            let text = as_text(field).trim().to_string();
            if !text.is_empty() {
                return text;
            }
        }
    }
    String::new()
}

fn object_text(object: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(value) = object.get(*key) {
            let text = as_text(value).trim().to_string();
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    None
}

fn json_vod(value: &Value, site: &Site) -> Vod {
    let id = json_field(value, &["vod_id", "id"]);
    let name = json_field(value, &["vod_name", "name"]);
    let mut vod = Vod {
        id,
        name,
        note: json_field(value, &["vod_remarks", "note", "vod_note"]),
        year: json_field(value, &["vod_year", "year"]),
        area: json_field(value, &["vod_area", "area"]),
        kind: json_field(value, &["type_name", "vod_type", "type"]),
        actor: json_field(value, &["vod_actor", "actor"]),
        director: json_field(value, &["vod_director", "director"]),
        source_key: site.key.clone(),
        source_name: site.name.clone(),
        updated: now_ts(),
        ..Default::default()
    };

    let pic = json_field(value, &["vod_pic", "pic", "vod_pic_slide"]);
    if !pic.is_empty() {
        vod.pic = resolve_url(&site.api, &pic);
    }

    let desc = json_field(
        value,
        &["vod_content", "vod_blurb", "vod_desc", "des", "desc"],
    );
    if !desc.is_empty() {
        vod.desc = clean_text(&desc);
    }

    let play_from = json_field(value, &["vod_play_from", "play_from"]);
    let play_url = json_field(value, &["vod_play_url", "play_url"]);
    vod.play_flags = parse_play_flags(&play_from, &play_url);
    vod
}

/// 解析 `vod_play_from` / `vod_play_url`。线路用 `$$$` 分隔，剧集用 `#`，
/// 名称与地址用第一个 `$` 分隔。
fn parse_play_flags(play_from: &str, play_url: &str) -> Vec<PlayFlag> {
    if play_url.trim().is_empty() {
        return Vec::new();
    }
    let names: Vec<&str> = if play_from.trim().is_empty() {
        Vec::new()
    } else {
        play_from.split("$$$").map(str::trim).collect()
    };

    let mut flags = Vec::new();
    for (index, line) in play_url.split("$$$").enumerate() {
        let episodes = parse_episode_text(line);
        if episodes.is_empty() {
            continue;
        }
        let name = names
            .get(index)
            .copied()
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("线路{}", index + 1));
        flags.push(PlayFlag { name, episodes });
    }
    flags
}

/// 解析单条线路的剧集文本：`名称$地址#名称$地址`。
fn parse_episode_text(text: &str) -> Vec<Episode> {
    let mut episodes = Vec::new();
    for part in text.split('#') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (name, url) = match part.split_once('$') {
            Some((name, url)) => (name.trim(), url.trim()),
            None => ("", part),
        };
        if url.is_empty() {
            continue;
        }
        let name = if name.is_empty() {
            format!("第{}集", episodes.len() + 1)
        } else {
            name.to_string()
        };
        episodes.push(Episode {
            name,
            url: url.to_string(),
        });
    }
    episodes
}

fn parse_json_categories(root: &Value) -> Vec<Category> {
    let mut categories: Vec<Category> = Vec::new();

    if let Some(array) = field(root, "class").and_then(|value| value.as_array()) {
        for (index, item) in array.iter().enumerate() {
            match item {
                Value::Object(object) => {
                    let id = object_text(object, &["type_id", "typeId", "id", "cid", "key"])
                        .unwrap_or_else(|| (index + 1).to_string());
                    let name = object_text(object, &["type_name", "typeName", "name", "title"])
                        .unwrap_or_else(|| id.clone());
                    if name.is_empty() {
                        continue;
                    }
                    let mut category = Category {
                        id,
                        name,
                        filters: Vec::new(),
                        selected: HashMap::new(),
                    };
                    if let Some(filters) = object.get("filters") {
                        category.filters = parse_filter_groups(filters);
                    }
                    categories.push(category);
                }
                Value::String(name) => {
                    let name = name.trim();
                    if name.is_empty() {
                        continue;
                    }
                    categories.push(Category {
                        id: (index + 1).to_string(),
                        name: name.to_string(),
                        ..Default::default()
                    });
                }
                _ => {}
            }
        }
    }

    // 顶层 filters 以分类 id 为键；`*` 表示所有分类共用。
    let top_filters = field(root, "filters");
    if let Some(top_filters) = top_filters {
        for category in &mut categories {
            if !category.filters.is_empty() {
                continue;
            }
            let groups = top_filters
                .get(category.id.as_str())
                .or_else(|| top_filters.get("*"))
                .map(parse_filter_groups)
                .unwrap_or_default();
            if !groups.is_empty() {
                category.filters = groups;
            }
        }
    }

    // 默认选中“全部”（空值），UI 可直接展示。
    for category in &mut categories {
        let keys: Vec<String> = category
            .filters
            .iter()
            .map(|group| group.key.clone())
            .filter(|key| !key.is_empty())
            .collect();
        for key in keys {
            category.selected.insert(key, String::new());
        }
    }

    categories
}

fn parse_filter_groups(value: &Value) -> Vec<FilterGroup> {
    let Some(array) = value.as_array() else {
        return Vec::new();
    };
    let mut groups = Vec::new();
    for (index, item) in array.iter().enumerate() {
        let Some(object) = item.as_object() else {
            continue;
        };
        let key = object_text(object, &["key", "k", "id", "type_id"])
            .unwrap_or_else(|| format!("filter{}", index));
        let name =
            object_text(object, &["name", "n", "title", "label"]).unwrap_or_else(|| key.clone());

        let values_value = object
            .get("value")
            .or_else(|| object.get("values"))
            .or_else(|| object.get("val"))
            .or_else(|| object.get("v"));
        let mut values = Vec::new();
        if let Some(values_array) = values_value.and_then(|v| v.as_array()) {
            for entry in values_array {
                if let Some(entry_object) = entry.as_object() {
                    // “全部”的 v 可能为空串，不能用 object_text。
                    let value_text = ["v", "value", "id", "key"]
                        .iter()
                        .find_map(|k| entry_object.get(*k))
                        .map(as_text)
                        .unwrap_or_default()
                        .trim()
                        .to_string();
                    let display = object_text(entry_object, &["n", "name", "label", "text"])
                        .unwrap_or_else(|| value_text.clone());
                    if value_text.is_empty() && display.is_empty() {
                        continue;
                    }
                    values.push((value_text, display));
                } else {
                    let text = as_text(entry).trim().to_string();
                    if !text.is_empty() {
                        values.push((text.clone(), text));
                    }
                }
            }
        }
        if values.is_empty() {
            continue;
        }
        groups.push(FilterGroup { key, name, values });
    }
    groups
}

fn json_page(root: &Value, request_page: i64, items: Vec<Vod>) -> VodPage {
    let reported_page = json_num(root, "page");
    let page = if reported_page > 0 {
        reported_page
    } else {
        request_page.max(1)
    };
    let page_count = json_num(root, "pagecount");
    let total = json_num(root, "total");
    let page_size = {
        let limit = json_num(root, "limit");
        if limit > 0 {
            limit
        } else {
            json_num(root, "pagesize")
        }
    };
    let has_more = compute_has_more(page, page_count, total, page_size, items.len());
    VodPage {
        items,
        page,
        page_count,
        total,
        has_more,
    }
}

fn compute_has_more(
    page: i64,
    page_count: i64,
    total: i64,
    page_size: i64,
    item_count: usize,
) -> bool {
    if page_count > 0 {
        return page < page_count;
    }
    if total > 0 {
        let size = if page_size > 0 {
            page_size
        } else if item_count > 0 {
            item_count as i64
        } else {
            0
        };
        return size > 0 && page * size < total;
    }
    // 没有总数时，只能看本页是否满页。
    page_size > 0 && item_count as i64 >= page_size
}

// ---------------------------------------------------------------------------
// XML 解析
// ---------------------------------------------------------------------------

/// 清洗 XML：去 BOM/控制字符，并把裸 `&` 转义。roxmltree 对这两类问题会直接失败。
///
/// CDATA 内部不做转义，否则会把 URL 里的 `&` 变成字面量 `&amp;`。
fn clean_xml(input: &str) -> String {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut out = String::with_capacity(input.len() + 32);
    let mut rest = input;
    loop {
        match rest.find("<![CDATA[") {
            Some(start) => {
                out.push_str(&sanitize_xml_text(&rest[..start]));
                let cdata_start = &rest[start..];
                match cdata_start.find("]]>") {
                    Some(end) => {
                        out.push_str(&cdata_start[..end + 3]);
                        rest = &cdata_start[end + 3..];
                    }
                    None => {
                        out.push_str(cdata_start);
                        break;
                    }
                }
            }
            None => {
                out.push_str(&sanitize_xml_text(rest));
                break;
            }
        }
    }
    out
}

fn sanitize_xml_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for (index, ch) in input.char_indices() {
        if ch == '\u{feff}' || ch == '\u{fffe}' || ch == '\u{ffff}' {
            continue;
        }
        if ch < '\u{20}' && ch != '\n' && ch != '\r' && ch != '\t' {
            continue;
        }
        if ch == '&' {
            let rest = &input[index + 1..];
            if is_valid_entity(rest) {
                out.push('&');
            } else {
                out.push_str("&amp;");
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn is_valid_entity(rest: &str) -> bool {
    const NAMED: [&str; 5] = ["amp;", "lt;", "gt;", "quot;", "apos;"];
    if NAMED.iter().any(|entity| rest.starts_with(entity)) {
        return true;
    }
    let Some(number) = rest.strip_prefix('#') else {
        return false;
    };
    let Some(end) = number.find(';') else {
        return false;
    };
    if end == 0 || end > 8 {
        return false;
    }
    let body = &number[..end];
    if body.starts_with('x') || body.starts_with('X') {
        let hex = &body[1..];
        !hex.is_empty() && hex.chars().all(|c| c.is_ascii_hexdigit())
    } else {
        body.chars().all(|c| c.is_ascii_digit())
    }
}

fn check_html(text: &str) -> Result<()> {
    let head: String = text
        .chars()
        .take(400)
        .collect::<String>()
        .to_ascii_lowercase();
    if head.contains("<html") || head.contains("<!doctype html") {
        bail!(
            "接口返回了 HTML 页面（地址可能失效或被拦截）：{}",
            truncate(text, 200)
        );
    }
    Ok(())
}

fn xml_parse(cleaned: &str) -> Result<roxmltree::Document<'_>> {
    roxmltree::Document::parse(cleaned)
        .map_err(|err| anyhow!("XML 解析失败：{}（响应：{}）", err, truncate(cleaned, 200)))
}

fn is_element(node: &roxmltree::Node<'_, '_>, name: &str) -> bool {
    node.is_element() && node.tag_name().name().eq_ignore_ascii_case(name)
}

fn attr_ci(node: &roxmltree::Node<'_, '_>, name: &str) -> String {
    node.attributes()
        .find(|attribute| attribute.name().eq_ignore_ascii_case(name))
        .map(|attribute| attribute.value().to_string())
        .unwrap_or_default()
}

fn attr_i64(node: &roxmltree::Node<'_, '_>, name: &str) -> i64 {
    attr_ci(node, name).trim().parse::<i64>().unwrap_or(0)
}

/// 拼接节点下所有文本节点（CDATA 在 roxmltree 中也表现为文本节点）。
fn text_of(node: &roxmltree::Node<'_, '_>) -> String {
    let mut text = String::new();
    for child in node.descendants() {
        if child.is_text() {
            if let Some(value) = child.text() {
                text.push_str(value);
            }
        }
    }
    text.trim().to_string()
}

fn child_text(node: &roxmltree::Node<'_, '_>, names: &[&str]) -> String {
    for child in node.children().filter(|child| child.is_element()) {
        let name = child.tag_name().name();
        if names
            .iter()
            .any(|candidate| name.eq_ignore_ascii_case(candidate))
        {
            let text = text_of(&child);
            if !text.is_empty() {
                return text;
            }
        }
    }
    String::new()
}

fn parse_xml_home(site: &Site, text: &str) -> Result<(Vec<Category>, Vec<Vod>)> {
    check_html(text)?;
    let cleaned = clean_xml(text);
    let document = xml_parse(&cleaned)?;

    let categories = parse_xml_categories(&document);

    let list = document.descendants().find(|node| is_element(node, "list"));
    let items: Vec<Vod> = match list {
        Some(list) => list
            .descendants()
            .filter(|node| is_element(node, "video"))
            .map(|node| xml_vod(&node, site))
            .collect(),
        None => document
            .descendants()
            .filter(|node| is_element(node, "video"))
            .map(|node| xml_vod(&node, site))
            .collect(),
    };

    Ok((categories, items))
}

fn parse_xml_categories(document: &roxmltree::Document<'_>) -> Vec<Category> {
    let Some(class_node) = document
        .descendants()
        .find(|node| is_element(node, "class"))
    else {
        return Vec::new();
    };

    let mut entries: Vec<(Option<i64>, Category)> = Vec::new();
    for (index, node) in class_node
        .children()
        .filter(|child| is_element(child, "ty"))
        .enumerate()
    {
        let name = text_of(&node);
        if name.is_empty() {
            continue;
        }
        let id = attr_ci(&node, "id");
        let id = if id.trim().is_empty() {
            (index + 1).to_string()
        } else {
            id.trim().to_string()
        };
        let sort = attr_ci(&node, "sort").trim().parse::<i64>().ok();
        entries.push((
            sort,
            Category {
                id,
                name,
                filters: Vec::new(),
                selected: HashMap::new(),
            },
        ));
    }

    // sort 可缺省；缺省的保持原顺序并排在末尾。
    entries.sort_by_key(|(sort, _)| sort.unwrap_or(i64::MAX));
    entries.into_iter().map(|(_, category)| category).collect()
}

fn parse_xml_list(site: &Site, text: &str, request_page: i64) -> Result<VodPage> {
    check_html(text)?;
    let cleaned = clean_xml(text);
    let document = xml_parse(&cleaned)?;

    if let Some(list) = document.descendants().find(|node| is_element(node, "list")) {
        let items: Vec<Vod> = list
            .descendants()
            .filter(|node| is_element(node, "video"))
            .map(|node| xml_vod(&node, site))
            .collect();
        let page = attr_i64(&list, "page");
        let page_count = attr_i64(&list, "pagecount");
        let total = attr_i64(&list, "recordcount");
        let page_size = attr_i64(&list, "pagesize");
        Ok(build_page(
            request_page,
            page,
            page_count,
            total,
            page_size,
            items,
        ))
    } else {
        // 少数接口把 video 直接放在 rss 下。
        let items: Vec<Vod> = document
            .descendants()
            .filter(|node| is_element(node, "video"))
            .map(|node| xml_vod(&node, site))
            .collect();
        Ok(build_page(request_page, 0, 0, 0, 0, items))
    }
}

fn parse_xml_detail(site: &Site, text: &str) -> Result<Option<Vod>> {
    check_html(text)?;
    let cleaned = clean_xml(text);
    let document = xml_parse(&cleaned)?;
    Ok(document
        .descendants()
        .find(|node| is_element(node, "video"))
        .map(|node| xml_vod(&node, site)))
}

fn xml_vod(node: &roxmltree::Node<'_, '_>, site: &Site) -> Vod {
    let mut vod = Vod {
        id: child_text(node, &["id", "vod_id"]),
        name: child_text(node, &["name", "vod_name"]),
        note: child_text(node, &["note", "remarks"]),
        year: child_text(node, &["year"]),
        area: child_text(node, &["area"]),
        kind: child_text(node, &["type"]),
        actor: child_text(node, &["actor"]),
        director: child_text(node, &["director"]),
        source_key: site.key.clone(),
        source_name: site.name.clone(),
        updated: now_ts(),
        ..Default::default()
    };

    let pic = child_text(node, &["pic"]);
    if !pic.is_empty() {
        vod.pic = resolve_url(&site.api, &pic);
    }
    let desc = child_text(node, &["des", "desc", "content"]);
    if !desc.is_empty() {
        vod.desc = clean_text(&desc);
    }
    if let Some(dl) = node.children().find(|child| is_element(child, "dl")) {
        vod.play_flags = parse_xml_play_flags(&dl);
    }
    vod
}

fn parse_xml_play_flags(dl: &roxmltree::Node<'_, '_>) -> Vec<PlayFlag> {
    let mut flags = Vec::new();
    for (index, dd) in dl
        .children()
        .filter(|child| is_element(child, "dd"))
        .enumerate()
    {
        let name = attr_ci(&dd, "flag");
        let name = if name.trim().is_empty() {
            format!("线路{}", index + 1)
        } else {
            name.trim().to_string()
        };
        let episodes = parse_episode_text(&text_of(&dd));
        if episodes.is_empty() {
            continue;
        }
        flags.push(PlayFlag { name, episodes });
    }
    flags
}

fn build_page(
    request_page: i64,
    reported_page: i64,
    page_count: i64,
    total: i64,
    page_size: i64,
    items: Vec<Vod>,
) -> VodPage {
    let page = if reported_page > 0 {
        reported_page
    } else {
        request_page.max(1)
    };
    let has_more = compute_has_more(page, page_count, total, page_size, items.len());
    VodPage {
        items,
        page,
        page_count,
        total,
        has_more,
    }
}

// ---------------------------------------------------------------------------
// 搜索/列表的通用响应解析
// ---------------------------------------------------------------------------

fn parse_vod_text(site: &Site, text: &str) -> Result<Vec<Vod>> {
    let trimmed = text.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        bail!("接口返回空内容");
    }
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        let root = parse_json_value(trimmed)?;
        return Ok(json_items(&root)
            .into_iter()
            .map(|item| json_vod(item, site))
            .collect());
    }
    if trimmed.starts_with('<') || trimmed.contains("<rss") {
        check_html(trimmed)?;
        let cleaned = clean_xml(trimmed);
        let document = xml_parse(&cleaned)?;
        return Ok(document
            .descendants()
            .filter(|node| is_element(node, "video"))
            .map(|node| xml_vod(&node, site))
            .collect());
    }
    bail!("无法识别的响应格式：{}", truncate(trimmed, 200))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site() -> Site {
        Site {
            key: "test".to_string(),
            name: "测试站".to_string(),
            api: "http://example.com/api.php/provide/vod/".to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn xml_home_parses_categories_and_videos() {
        let xml = r#"<rss>
            <class>
                <ty id="2" sort="2">剧集</ty>
                <ty id="1" sort="1">电影</ty>
            </class>
            <list page="1" pagecount="3" pagesize="20" recordcount="50">
                <video>
                    <id>7</id><name>测试 &amp; 影片</name><pic>//img.example/x.jpg</pic>
                    <note>更新</note><year>2024</year><area>大陆</area><type>剧情</type>
                    <des><![CDATA[<p>简介</p>]]></des>
                </video>
            </list>
        </rss>"#;

        let (categories, vods) = parse_xml_home(&site(), xml).unwrap();
        assert_eq!(categories.len(), 2);
        assert_eq!(categories[0].id, "1");
        assert_eq!(categories[1].id, "2");
        assert_eq!(vods.len(), 1);
        assert_eq!(vods[0].id, "7");
        assert_eq!(vods[0].name, "测试 & 影片");
        assert_eq!(vods[0].pic, "http://img.example/x.jpg");
        assert_eq!(vods[0].kind, "剧情");
        assert_eq!(vods[0].desc, "简介");
        assert_eq!(vods[0].source_key, "test");
    }

    #[test]
    fn xml_list_handles_bare_ampersand_and_episodes() {
        let xml = r#"<rss><list page="2" pagecount="5" pagesize="20" recordcount="99">
            <video><id>1</id><name>A & B</name>
                <dl><dd flag="m3u8">第1集$http://a/1.m3u8#第2集$http://a/2.m3u8</dd></dl>
            </video>
        </list></rss>"#;

        let page = parse_xml_list(&site(), xml, 1).unwrap();
        assert_eq!(page.page, 2);
        assert_eq!(page.page_count, 5);
        assert_eq!(page.total, 99);
        assert!(page.has_more);
        assert_eq!(page.items[0].name, "A & B");
        assert_eq!(page.items[0].play_flags[0].episodes.len(), 2);
        assert_eq!(page.items[0].play_flags[0].name, "m3u8");
    }

    #[test]
    fn xml_cdata_keeps_bare_ampersand_in_url() {
        let xml = r#"<rss><list page="1" pagecount="1"><video>
            <id>1</id><name>片</name>
            <dl><dd flag="m3u8"><![CDATA[第1集$http://a/x.m3u8?token=1&sign=2]]></dd></dl>
        </video></list></rss>"#;

        let page = parse_xml_list(&site(), xml, 1).unwrap();
        assert_eq!(
            page.items[0].play_flags[0].episodes[0].url,
            "http://a/x.m3u8?token=1&sign=2"
        );
    }

    #[test]
    fn json_home_supports_wrapped_data_and_filters() {
        let text = r#"prefix {"class":[
            {"type_id":1,"type_name":"电影"},
            {"id":"2","name":"剧集","filters":[{"key":"area","name":"地区","value":[{"n":"全部","v":""},{"n":"大陆","v":"大陆"}]}]}
        ],"filters":{"1":[{"key":"year","name":"年份","value":[{"n":"全部","v":""},{"n":"2024","v":"2024"}]}]},
        "page":1,"pagecount":3,"total":50,
        "list":[{"vod_id":1,"vod_name":"片名","vod_year":2024,"type_name":"剧情",
            "vod_play_from":"m3u8$$$qq",
            "vod_play_url":"第1集$http://a/1.m3u8#第2集$http://a/2.m3u8$$$正片$http://b/x.mp4"}]}"#;

        let root = parse_json_value(text).unwrap();
        let categories = parse_json_categories(&root);
        assert_eq!(categories.len(), 2);
        assert_eq!(categories[0].id, "1");
        assert!(categories[0].selected.contains_key("year"));
        assert_eq!(categories[1].filters.len(), 1);
        assert_eq!(categories[1].filters[0].values[0].0, "");

        let items = json_items(&root);
        assert_eq!(items.len(), 1);
        let vod = json_vod(items[0], &site());
        assert_eq!(vod.id, "1");
        assert_eq!(vod.year, "2024");
        assert_eq!(vod.play_flags.len(), 2);
        assert_eq!(vod.play_flags[1].name, "qq");
        assert_eq!(vod.play_flags[1].episodes[0].name, "正片");

        let page = json_page(&root, 1, vec![vod]);
        assert!(page.has_more);
    }

    #[test]
    fn json_play_url_without_names_gets_defaults() {
        let flags = parse_play_flags("", "http://a/only.m3u8");
        assert_eq!(flags.len(), 1);
        assert_eq!(flags[0].name, "线路1");
        assert_eq!(flags[0].episodes[0].name, "第1集");
    }

    #[test]
    fn parser_request_builds_tvbox_style_url() {
        assert_eq!(
            build_parser_request("https://jx.example/?url=", "https://a/1.m3u8"),
            "https://jx.example/?url=https%3A%2F%2Fa%2F1.m3u8"
        );
        assert_eq!(
            build_parser_request("https://jx.example/{url}/play", "https://a/1.m3u8"),
            "https://jx.example/https%3A%2F%2Fa%2F1.m3u8/play"
        );
    }
}
