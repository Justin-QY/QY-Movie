//! TVBox / AVBox configuration loading and parsing.
//!
//! A configuration is either a JSON document with `sites[]` / `parses[]` /
//! `lives[]`, or an "API depot" JSON document with `urls[]` that points at
//! several such configurations.

use crate::model::{ConfigLine, Headers, LiveEntry, Parse, ParsedConfig, Site};
use crate::net::{with_params, HttpClient};
use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub enum ConfigDoc {
    Sites(ParsedConfig),
    /// An API depot. The caller should pick one URL and load it.
    Depot(Vec<ConfigLine>),
}

/// Parse one configuration line. Formats:
///   - `name<TAB>url`
///   - `name | url`
///   - `name,url` (only when the part after the comma looks like a URL)
///   - `url`
pub fn parse_config_line(line: &str) -> Option<ConfigLine> {
    let line = line.trim().trim_start_matches('\u{feff}');
    if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
        return None;
    }
    if let Some((name, url)) = line.split_once('\t') {
        let url = url.trim();
        if !url.is_empty() {
            return Some(ConfigLine {
                name: name.trim().to_string(),
                url: url.to_string(),
            });
        }
    }
    if let Some((name, url)) = line.split_once(" | ") {
        let url = url.trim();
        if !url.is_empty() {
            return Some(ConfigLine {
                name: name.trim().to_string(),
                url: url.to_string(),
            });
        }
    }
    if line.starts_with('{') || line.starts_with('[') {
        return Some(ConfigLine {
            name: "本地配置内容".to_string(),
            url: line.to_string(),
        });
    }
    if let Some((name, url)) = line.split_once(',') {
        let url = url.trim();
        if url.starts_with("http") || url.starts_with("file") || url.starts_with("clan") {
            return Some(ConfigLine {
                name: name.trim().to_string(),
                url: url.to_string(),
            });
        }
    }
    Some(ConfigLine {
        name: friendly_name(line),
        url: line.to_string(),
    })
}

pub fn parse_config_lines(text: &str) -> Vec<ConfigLine> {
    let trimmed = text.trim().trim_start_matches('\u{feff}').trim();
    if (trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']'))
    {
        return vec![ConfigLine {
            name: "JSON 配置".to_string(),
            url: trimmed.to_string(),
        }];
    }
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(c) = parse_config_line(line) {
            if !out.iter().any(|x: &ConfigLine| x.url == c.url) {
                out.push(c);
            }
        }
    }
    out
}

fn friendly_name(url: &str) -> String {
    if url.starts_with('{') {
        return "JSON 配置".to_string();
    }
    if let Ok(parsed) = url::Url::parse(url) {
        if let Some(host) = parsed.host_str() {
            return host.to_string();
        }
    }
    Path::new(url)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "配置".to_string())
}

/// Resolve a configuration address to something readable by `load_config`.
pub fn normalize_config_url(input: &str) -> (String, bool) {
    let mut url = input.trim().to_string();
    let mut encrypted = false;
    if let Some(pos) = url.find(";pk;") {
        url.truncate(pos);
        encrypted = true;
    }
    if let Some(rest) = url.strip_prefix("clan://localhost/") {
        return (rest.to_string(), encrypted);
    }
    if let Some(rest) = url.strip_prefix("file:///") {
        return (rest.to_string(), encrypted);
    }
    if let Some(rest) = url.strip_prefix("file://") {
        return (rest.to_string(), encrypted);
    }
    if !url.starts_with("http://") && !url.starts_with("https://") && !url.starts_with('{') {
        // Local file that exists?
        if Path::new(&url).exists() {
            return (url, encrypted);
        }
        if !url.contains("://") {
            url = format!("http://{}", url);
        }
    }
    (url, encrypted)
}

fn read_local(path: &str) -> Result<String> {
    let data = std::fs::read(path).with_context(|| format!("读取本地配置失败: {}", path))?;
    if let Some((enc, bom)) = encoding_rs::Encoding::for_bom(&data) {
        let (text, _, _) = enc.decode(&data[bom..]);
        return Ok(text.into_owned());
    }
    match String::from_utf8(data.clone()) {
        Ok(s) => Ok(s),
        Err(_) => {
            let (text, _, _) = encoding_rs::GBK.decode(&data);
            Ok(text.into_owned())
        }
    }
}

/// Fetch or read a configuration. `input` may be a URL, a local path, or the
/// JSON content itself.
pub async fn load_config(input: &str, http: &HttpClient) -> Result<ConfigDoc> {
    let input = input.trim();
    if input.is_empty() {
        bail!("配置地址为空");
    }
    let (resolved, encrypted) = normalize_config_url(input);
    let source_label = resolved.clone();
    let raw = if resolved.starts_with('{') || resolved.starts_with('[') {
        resolved
    } else if resolved.starts_with("http://") || resolved.starts_with("https://") {
        http.get_text(&resolved, &Headers::new())
            .await
            .with_context(|| format!("下载配置失败: {}", resolved))?
    } else {
        read_local(&resolved)?
    };
    let trimmed = raw.trim_start_matches('\u{feff}').trim();
    if !trimmed.starts_with('{') && !trimmed.starts_with('[') {
        if encrypted {
            bail!("该配置使用了 ;pk; 加密，桌面版暂不支持解密，请换用明文配置");
        }
        bail!("配置内容不是 JSON: {}", crate::net::truncate(trimmed, 160));
    }
    parse_config(&raw, &source_label)
}

/// Parse a configuration document.
pub fn parse_config(raw: &str, source_url: &str) -> Result<ConfigDoc> {
    let text = trim_json(raw);
    let root: Value = serde_json::from_str(&text)
        .with_context(|| format!("配置 JSON 解析失败: {}", crate::net::truncate(&text, 200)))?;
    let obj = root.as_object().context("配置根节点不是对象")?;

    let has_sites = obj.contains_key("sites");
    let urls = obj.get("urls").and_then(|v| v.as_array());
    if !has_sites {
        if let Some(urls) = urls {
            let mut lines = Vec::new();
            for item in urls {
                match item {
                    Value::String(s) => {
                        if let Some(line) = parse_config_line(s) {
                            lines.push(line);
                        }
                    }
                    Value::Object(o) => {
                        let name = o
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let url = o
                            .get("url")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        if !url.is_empty() {
                            lines.push(ConfigLine {
                                name: if name.is_empty() {
                                    friendly_name(&url)
                                } else {
                                    name
                                },
                                url,
                            });
                        }
                    }
                    _ => {}
                }
            }
            if !lines.is_empty() {
                return Ok(ConfigDoc::Depot(lines));
            }
        }
    }

    let sites = parse_sites(obj.get("sites"));
    let parses = parse_parses(obj.get("parses"));
    let lives = parse_lives(obj.get("lives"));
    let mut hosts = Headers::new();
    if let Some(arr) = obj.get("hosts").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(s) = item.as_str() {
                if let Some((k, v)) = s.split_once('=') {
                    hosts.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }
    } else if let Some(map) = obj.get("hosts").and_then(|v| v.as_object()) {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                hosts.insert(k.clone(), s.to_string());
            }
        }
    }
    let ads = obj
        .get("ads")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let rules = obj
        .get("rules")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let logo = obj
        .get("logo")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let spider = obj
        .get("spider")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    if sites.is_empty() {
        if lives.is_empty() {
            if let Some(lines) = urls {
                let _ = lines;
                bail!("配置中没有可用的 sites，且不是有效的接口仓库");
            }
            bail!("配置中没有 sites（站点列表）");
        }
    }

    Ok(ConfigDoc::Sites(ParsedConfig {
        sites,
        parses,
        lives,
        hosts,
        ads,
        rules,
        logo,
        spider,
        raw: raw.to_string(),
        source_url: source_url.to_string(),
        depot: Vec::new(),
    }))
}

fn trim_json(raw: &str) -> String {
    let text = raw.trim_start_matches('\u{feff}').trim();
    let start = text.find('{');
    let end = text.rfind('}');
    match (start, end) {
        (Some(s), Some(e)) if e > s => text[s..=e].to_string(),
        _ => text.to_string(),
    }
}

fn text_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn int_of(v: Option<&Value>, default: i64) -> i64 {
    match v {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(default),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(default),
        Some(Value::Bool(b)) => *b as i64,
        _ => default,
    }
}

fn parse_sites(value: Option<&Value>) -> Vec<Site> {
    let Some(arr) = value.and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let Some(o) = item.as_object() else { continue };
        let key = text_of(o.get("key"));
        let api = text_of(o.get("api"));
        if key.is_empty() || api.is_empty() {
            continue;
        }
        let name = {
            let n = text_of(o.get("name"));
            if n.is_empty() {
                key.clone()
            } else {
                n
            }
        };
        let mut header = Headers::new();
        if let Some(h) = o.get("header").and_then(|v| v.as_object()) {
            for (k, v) in h {
                let value = match v {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    _ => continue,
                };
                if !k.trim().is_empty() && !value.trim().is_empty() {
                    header.insert(k.trim().to_string(), value.trim().to_string());
                }
            }
        }
        let categories = o
            .get("categories")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let kind = int_of(o.get("type"), 0) as i32;
        let searchable = int_of(o.get("searchable"), 1) != 0;
        let filterable = if key.starts_with("py_") {
            true
        } else {
            int_of(o.get("filterable"), 1) != 0
        };
        out.push(Site {
            key,
            name,
            api,
            kind,
            searchable,
            quick_search: int_of(o.get("quickSearch"), 1) != 0,
            filterable,
            changeable: int_of(o.get("changeable"), 1) != 0,
            play_url: text_of(o.get("playUrl")),
            ext: text_of(o.get("ext")),
            jar: text_of(o.get("jar")),
            player_type: int_of(o.get("playerType"), -1) as i32,
            categories,
            header,
            hide: int_of(o.get("hide"), 0) != 0,
            icon: text_of(o.get("icon")),
            style: text_of(o.get("style")),
            timeout: int_of(o.get("timeout"), 0).max(0) as u64,
            indexs: int_of(o.get("indexs"), 0) as i32,
        });
    }
    out
}

fn parse_parses(value: Option<&Value>) -> Vec<Parse> {
    let Some(arr) = value.and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let Some(o) = item.as_object() else { continue };
        let name = text_of(o.get("name"));
        let url = text_of(o.get("url"));
        if name.is_empty() && url.is_empty() {
            continue;
        }
        out.push(Parse {
            name: if name.is_empty() { url.clone() } else { name },
            kind: int_of(o.get("type"), 0) as i32,
            url,
            ext: o.get("ext").cloned().unwrap_or(Value::Null),
        });
    }
    out
}

fn parse_lives(value: Option<&Value>) -> Vec<LiveEntry> {
    let Some(arr) = value.and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let Some(o) = item.as_object() else { continue };
        let url = text_of(o.get("url"));
        let mut channels = Vec::new();
        if let Some(list) = o.get("channels").and_then(|v| v.as_array()) {
            for c in list {
                match c {
                    Value::String(s) => channels.push(s.clone()),
                    Value::Object(co) => {
                        let n = text_of(co.get("name"));
                        let u = text_of(co.get("url"));
                        let g = text_of(co.get("group"));
                        if !u.is_empty() {
                            if g.is_empty() {
                                channels.push(format!("{},{}", n, u));
                            } else {
                                channels.push(g);
                                channels.push(format!("{},{}", n, u));
                            }
                        }
                    }
                    _ => {}
                }
            }
        } else if let Some(s) = o.get("channels").and_then(|v| v.as_str()) {
            channels.extend(s.lines().map(|l| l.to_string()));
        }
        let groups = o
            .get("groups")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        if url.is_empty() && channels.is_empty() {
            continue;
        }
        out.push(LiveEntry {
            name: {
                let n = text_of(o.get("name"));
                if n.is_empty() {
                    "直播".to_string()
                } else {
                    n
                }
            },
            url,
            epg: text_of(o.get("epg")),
            logo: text_of(o.get("logo")),
            player_type: int_of(o.get("playerType"), -1) as i32,
            groups,
            channels,
        });
    }
    out
}

/// Expand one depot URL into a full configuration URL list. Used when the user
/// pastes a URL that points at another depot.
pub async fn expand_depot(url: &str, http: &HttpClient, depth: usize) -> Result<Vec<ConfigLine>> {
    if depth > 3 {
        bail!("接口仓库嵌套过深");
    }
    let (resolved, _) = normalize_config_url(url);
    let raw = http.get_text(&resolved, &Headers::new()).await?;
    match parse_config(&raw, &resolved)? {
        ConfigDoc::Sites(_) => Ok(vec![ConfigLine {
            name: friendly_name(&resolved),
            url: url.to_string(),
        }]),
        ConfigDoc::Depot(lines) => Ok(lines),
    }
}

pub fn join_config_lines(lines: &[ConfigLine]) -> String {
    lines
        .iter()
        .map(|l| {
            if l.name.trim().is_empty() || l.name == l.url {
                l.url.clone()
            } else {
                format!("{}\t{}", l.name, l.url)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Add a parameter to a URL (used by the settings page's test button).
pub fn append_query(url: &str, key: &str, value: &str) -> String {
    with_params(url, &[(key, value)])
}

/// Best-effort configuration name.
pub fn config_title(cfg: &ParsedConfig) -> String {
    if !cfg.logo.is_empty() {
        return "QY Movie".to_string();
    }
    if let Some(site) = cfg.sites.iter().find(|s| !s.hide) {
        return site.name.clone();
    }
    "QY Movie".to_string()
}

/// Ensure a path exists, returning it.
pub fn ensure_dir(path: PathBuf) -> PathBuf {
    let _ = std::fs::create_dir_all(&path);
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "sites": [
            {"key":"a","name":"A","type":1,"api":"http://x/api","searchable":0},
            {"key":"b","type":3,"api":"http://x/spider","hide":1}
        ],
        "parses": [{"name":"p","type":1,"url":"http://jx/?url=","ext":{"flag":["qq"]}}],
        "lives": [{"name":"L","url":"http://x/live.m3u","epg":"http://x/epg.xml"}],
        "hosts": ["a.com=1.2.3.4"],
        "ads": ["ad.example.com"]
    }"#;

    #[test]
    fn parses_sites_parses_and_lives() {
        let doc = parse_config(SAMPLE, "test").expect("config");
        let ConfigDoc::Sites(cfg) = doc else {
            panic!("expected sites");
        };
        assert_eq!(cfg.sites.len(), 2);
        assert_eq!(cfg.sites[0].name, "A");
        assert!(!cfg.sites[0].searchable);
        assert!(cfg.sites[1].hide);
        assert_eq!(cfg.parses.len(), 1);
        assert_eq!(cfg.parses[0].flags(), vec!["qq".to_string()]);
        assert_eq!(cfg.lives.len(), 1);
        assert_eq!(cfg.hosts.get("a.com").map(String::as_str), Some("1.2.3.4"));
        assert_eq!(cfg.ads, vec!["ad.example.com".to_string()]);
    }

    #[test]
    fn depot_is_detected() {
        let doc =
            parse_config(r#"{"urls":[{"name":"x","url":"http://x/c.json"}]}"#, "d").expect("depot");
        match doc {
            ConfigDoc::Depot(lines) => {
                assert_eq!(lines.len(), 1);
                assert_eq!(lines[0].name, "x");
            }
            _ => panic!("expected depot"),
        }
    }

    #[test]
    fn signed_url_is_stripped() {
        let (url, encrypted) = normalize_config_url("http://x/c.json;pk;secret");
        assert!(encrypted);
        assert_eq!(url, "http://x/c.json");
    }

    #[test]
    fn json_content_is_one_config_line() {
        let lines = parse_config_lines("{\n  \"sites\": []\n}\n");
        assert_eq!(lines.len(), 1);
        assert!(lines[0].url.starts_with('{'));
    }
}
