//! 直播源解析。
//!
//! TVBox / AVBox 的 `lives[]` 条目通常指向一个 M3U 或 TXT 播放列表，也有的
//! 直接把频道行内嵌在 `channels` 字符串数组里。本模块负责把这些内容统一解析为
//! [`LivePlaylist`]，并尽量兼容常见的变体写法。
//!
//! 支持的格式：
//! - M3U / M3U8：`#EXTINF` 属性、`#EXTVLCOPT`、`x-tvg-url` / `url-tvg` 等；
//! - TVBox 常见 TXT：`分组,#genre#`、`名称,地址`、`地址#备用地址`、`地址$代理头`；
//! - HTTP(S)、`file://`、Windows 盘符路径与普通本地路径；
//! - 返回 JSON 且内嵌 `lives` / `channels` 的配置。

use crate::model::{Headers, LiveChannel, LiveEntry, LiveGroup, LivePlaylist};
use crate::net::{with_params, HttpClient};
use anyhow::{bail, Context, Result};
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// 直播源客户端。内部复用全局的 [`HttpClient`]。
#[derive(Clone)]
pub struct LiveClient {
    pub http: HttpClient,
}

impl LiveClient {
    pub fn new(http: HttpClient) -> Self {
        Self { http }
    }

    /// 加载一个 `lives[]` 条目。
    ///
    /// `entry.url` 为空时改用 `entry.channels`；两者都存在时会合并。
    /// 返回结果已经按 `entry.groups` 过滤，并在组内按 URL 去重。
    pub async fn load(&self, entry: &LiveEntry) -> anyhow::Result<LivePlaylist> {
        let default_group = clean_group(&entry.name);
        let allowed = if entry.groups.is_empty() {
            None
        } else {
            Some(entry.groups.as_slice())
        };

        let mut out = LivePlaylist::default();
        let mut has_source = false;

        // 1. 读取 entry.url 指向的远程或本地播放列表。
        let url = entry.url.trim().trim_start_matches('\u{feff}').trim();
        if !url.is_empty() {
            let content = self.read_source(url).await?;
            if !strip_bom(&content).trim().is_empty() {
                let parsed = parse_content(&content, &default_group);
                merge_playlist(&mut out, &parsed, allowed);
                has_source = true;
            }
        }

        // 2. 合并直接内嵌在 channels 里的频道行。多行字符串也会被保留。
        if entry.channels.iter().any(|line| !line.trim().is_empty()) {
            let inline = entry.channels.join("\n");
            let parsed = parse_content(&inline, &default_group);
            merge_playlist(&mut out, &parsed, allowed);
            has_source = true;
        }

        if !has_source {
            bail!("直播源为空");
        }

        // EPG 优先级：entry.epg > M3U 头部 x-tvg-url > 空。
        let entry_epg = entry.epg.trim().trim_start_matches('\u{feff}').trim();
        if !entry_epg.is_empty() {
            out.epg = entry_epg.to_string();
        }

        if out.groups.is_empty() {
            bail!("直播源为空");
        }

        Ok(out)
    }

    /// 读取 HTTP、file:// 或普通本地路径。
    async fn read_source(&self, url: &str) -> Result<String> {
        let lower = url.to_ascii_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") {
            let headers = Headers::new();
            self.http
                .get_text(url, &headers)
                .await
                .with_context(|| format!("读取直播源失败: {}", url))
        } else if lower.starts_with("file://") {
            let path = file_url_to_path(url)
                .ok_or_else(|| anyhow::anyhow!("读取直播源失败: 无效的本地地址 {}", url))?;
            read_local_file(&path)
        } else {
            // Windows 盘符（D:\live.txt）、UNC 与相对路径都按本地文件处理。
            read_local_file(Path::new(url))
        }
    }
}

/// 解析 M3U / M3U8 文本。
///
/// `default_group` 用于没有 `group-title` / `tvg-group` 的频道，通常传条目名称。
pub fn parse_m3u(content: &str, default_group: &str) -> LivePlaylist {
    let default_group = clean_group(default_group);
    let mut out = LivePlaylist::default();
    let mut pending: Option<Draft> = None;

    let text = normalize_newlines(strip_bom(content));
    for raw in text.lines() {
        let line = raw.trim().trim_start_matches('\u{feff}').trim();
        if line.is_empty() {
            continue;
        }

        // 处理 #EXT... 标签。URL 行不以此开头。
        if let Some(rest) = line.strip_prefix('#') {
            let head_end = rest
                .find(|c: char| c == ':' || c.is_whitespace())
                .unwrap_or(rest.len());
            let head = &rest[..head_end];
            let tail = &rest[head_end..];

            if head.eq_ignore_ascii_case("EXTM3U") {
                // 头部可能带 x-tvg-url / url-tvg / tvg-url。
                if out.epg.is_empty() {
                    let attrs = parse_attrs(tail);
                    out.epg = attr_value(&attrs, &["x-tvg-url", "url-tvg", "tvg-url"]);
                }
                continue;
            }

            if head.eq_ignore_ascii_case("EXTINF") {
                let (attrs_text, name_text) = split_extinf(tail);
                let attrs = parse_attrs(attrs_text);

                let mut name = name_text.trim().to_string();
                if name.is_empty() {
                    // 逗号后没有名称时退回 tvg-name。
                    name = attr_value(&attrs, &["tvg-name"]);
                }
                let logo = attr_value(&attrs, &["tvg-logo", "logo"]);
                let group = attr_value(&attrs, &["group-title", "tvg-group"]);

                pending = Some(Draft { name, group, logo });
                continue;
            }

            // 部分 M3U 用 #EXTGRP:分组 指定分组。
            if head.eq_ignore_ascii_case("EXTGRP") {
                if let Some(draft) = pending.as_mut() {
                    let group = tail.trim_start_matches(':').trim();
                    if !group.is_empty() {
                        draft.group = group.to_string();
                    }
                }
            }

            // #EXTVLCOPT、#KODIPROP 以及普通注释都直接忽略。
            continue;
        }

        // 普通行是 URL。没有 #EXTINF 的孤立 URL 不生成频道，避免把媒体列表误当频道。
        if let Some(draft) = pending.take() {
            let group = if draft.group.trim().is_empty() {
                default_group.as_str()
            } else {
                draft.group.trim()
            };
            add_channel(&mut out, &draft.name, line, &draft.logo, group);
        }
    }

    out
}

/// 解析 TVBox 常见 TXT 直播格式。
///
/// 形如：
/// ```text
/// 央视频道,#genre#
/// CCTV-1,http://live.example/cctv1.m3u8
/// ```
pub fn parse_txt(content: &str) -> LivePlaylist {
    let text = strip_bom(content);

    // 容错：有些配置把 M3U 内容错标成 txt。
    if is_m3u_text(text) {
        return parse_m3u(text, "未分组");
    }

    let mut out = LivePlaylist::default();
    let mut current_group = String::new();
    let normalized = normalize_newlines(text);

    for raw in normalized.lines() {
        let line = raw.trim().trim_start_matches('\u{feff}').trim();
        if line.is_empty() {
            continue;
        }

        // 分组行：`分组,#genre#`，也兼容 #genre# 出现在行首或行中。
        let lower = line.to_ascii_lowercase();
        if let Some(pos) = lower.find("#genre#") {
            let prefix = line[..pos].trim();
            let mut name = prefix
                .split(|c| c == ',' || c == '，')
                .next()
                .unwrap_or("")
                .trim();

            // 兼容 `#genre#分组` / `#genre#,分组` 这种标记在前的写法。
            if name.is_empty() {
                let after = line[pos + "#genre#".len()..].trim();
                name = after
                    .trim_start_matches(|c| c == ',' || c == '，')
                    .trim()
                    .split(|c| c == ',' || c == '，')
                    .next()
                    .unwrap_or("")
                    .trim();
            }

            current_group = clean_group(name);
            continue;
        }

        // 其他 # 开头的注释行忽略。
        if line.starts_with('#') {
            continue;
        }

        // 只按第一个逗号切分，地址里可能还有逗号。
        let Some((name, rest)) = line.split_once(',').or_else(|| line.split_once('，')) else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }

        // `url1#url2` 只取第一个地址；`url$代理头` 只取 `$` 前的地址。
        let mut address = rest.trim();
        if let Some(pos) = address.find('#') {
            address = &address[..pos];
        }
        if let Some(pos) = address.find('$') {
            address = &address[..pos];
        }
        let address = address.trim();
        if address.is_empty() {
            continue;
        }

        let group = if current_group.is_empty() {
            "未分组"
        } else {
            current_group.as_str()
        };
        add_channel(&mut out, name, address, "", group);
    }

    out
}

/// 生成频道的 EPG 地址，例如 `http://epg.example/e.xml?channel=CCTV-1`。
///
/// 没有 EPG 或频道名时返回空字符串。
pub fn channel_epg(playlist: &LivePlaylist, channel: &LiveChannel) -> String {
    let base = if !playlist.epg.trim().is_empty() {
        playlist.epg.trim()
    } else {
        channel.epg.trim()
    };
    if base.is_empty() || channel.name.trim().is_empty() {
        return String::new();
    }
    let base = base.trim_end_matches(|c| c == '?' || c == '&');
    with_params(base, &[("channel", channel.name.as_str())])
}

// ---------------------------------------------------------------------------
// 内部辅助
// ---------------------------------------------------------------------------

struct Draft {
    name: String,
    group: String,
    logo: String,
}

/// 根据内容自动识别 M3U / TXT / JSON。
fn parse_content(content: &str, default_group: &str) -> LivePlaylist {
    let text = strip_bom(content);
    let trimmed = text.trim_start();

    if trimmed.starts_with('{') {
        if let Some(playlist) = parse_json_playlist(trimmed, default_group) {
            return playlist;
        }
    }
    parse_auto(text, default_group)
}

fn parse_auto(content: &str, default_group: &str) -> LivePlaylist {
    let text = strip_bom(content);
    let trimmed = text.trim_start();
    let is_m3u = trimmed
        .get(..7)
        .map(|head| head.eq_ignore_ascii_case("#EXTM3U") || head.eq_ignore_ascii_case("#EXTINF"))
        .unwrap_or(false);

    if is_m3u {
        parse_m3u(text, default_group)
    } else {
        parse_txt(text)
    }
}

fn is_m3u_text(text: &str) -> bool {
    text.trim_start()
        .get(..7)
        .map(|head| head.eq_ignore_ascii_case("#EXTM3U"))
        .unwrap_or(false)
}

fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

fn normalize_newlines(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_string();
    }
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn clean_group(group: &str) -> String {
    let group = group.trim().trim_start_matches('\u{feff}').trim();
    if group.is_empty() {
        "未分组".to_string()
    } else {
        group.to_string()
    }
}

/// 把频道加入播放列表，并保持分组首次出现的顺序。
fn add_channel(pl: &mut LivePlaylist, name: &str, url: &str, logo: &str, group: &str) {
    let name = name.trim();
    let url = url.trim();
    if name.is_empty() || url.is_empty() {
        return;
    }

    let group_name = clean_group(group);
    let channel = LiveChannel {
        name: name.to_string(),
        url: url.to_string(),
        logo: logo.trim().to_string(),
        group: group_name.clone(),
        epg: String::new(),
    };

    if let Some(target) = pl.groups.iter_mut().find(|g| g.name == group_name) {
        target.channels.push(channel);
    } else {
        pl.groups.push(LiveGroup {
            name: group_name,
            channels: vec![channel],
        });
    }
}

/// 合并播放列表：保持分组首次出现顺序，组内按 URL 去重，并按白名单过滤分组。
fn merge_playlist(dst: &mut LivePlaylist, src: &LivePlaylist, allowed: Option<&[String]>) {
    // 记录目标列表中每个分组已有的 URL，避免重复。
    let mut seen: HashMap<String, HashSet<String>> = HashMap::new();
    for group in &dst.groups {
        seen.entry(group.name.clone())
            .or_default()
            .extend(group.channels.iter().map(|c| c.url.trim().to_string()));
    }

    for group in &src.groups {
        let group_name = clean_group(&group.name);

        if let Some(allowed) = allowed {
            if !allowed
                .iter()
                .any(|name| name.trim() == group_name.as_str())
            {
                continue;
            }
        }

        for channel in &group.channels {
            let name = channel.name.trim();
            let url = channel.url.trim();
            if name.is_empty() || url.is_empty() {
                continue;
            }

            let urls = seen.entry(group_name.clone()).or_default();
            if !urls.insert(url.to_string()) {
                continue;
            }

            let target = match dst.groups.iter().position(|g| g.name == group_name) {
                Some(index) => index,
                None => {
                    dst.groups.push(LiveGroup {
                        name: group_name.clone(),
                        channels: Vec::new(),
                    });
                    dst.groups.len() - 1
                }
            };
            dst.groups[target].channels.push(LiveChannel {
                name: name.to_string(),
                url: url.to_string(),
                logo: channel.logo.trim().to_string(),
                group: group_name.clone(),
                epg: channel.epg.trim().to_string(),
            });
        }
    }

    if dst.epg.trim().is_empty() && !src.epg.trim().is_empty() {
        dst.epg = src.epg.trim().to_string();
    }
}

// ---------------------------------------------------------------------------
// M3U 属性解析
// ---------------------------------------------------------------------------

fn attr_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // 同时支持双引号、单引号和无引号属性，忽略大小写。
        Regex::new(r#"(?i)(\w[\w-]*)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s,]+))"#)
            .expect("直播源属性正则表达式无效")
    })
}

/// 解析 `#EXTINF` 或 `#EXTM3U` 行里的 `key="value"` 属性。
fn parse_attrs(text: &str) -> HashMap<String, String> {
    let mut attrs = HashMap::new();
    for caps in attr_regex().captures_iter(text) {
        let Some(key) = caps.get(1) else {
            continue;
        };
        let value = caps
            .get(2)
            .or_else(|| caps.get(3))
            .or_else(|| caps.get(4))
            .map(|m| m.as_str())
            .unwrap_or("")
            .trim();
        attrs
            .entry(key.as_str().to_ascii_lowercase())
            .or_insert_with(|| value.to_string());
    }
    attrs
}

/// 按给定顺序取第一个非空属性。
fn attr_value(attrs: &HashMap<String, String>, keys: &[&str]) -> String {
    for key in keys {
        if let Some(value) = attrs.get(*key) {
            let value = value.trim();
            if !value.is_empty() {
                return value.to_string();
            }
        }
    }
    String::new()
}

/// 将 `#EXTINF` 后的内容拆成“属性部分”和“显示名称部分”。
///
/// 只在引号外的第一个逗号处切分，避免 logo 等属性里的逗号干扰。
fn split_extinf(body: &str) -> (&str, &str) {
    let mut in_double = false;
    let mut in_single = false;
    for (index, ch) in body.char_indices() {
        match ch {
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            ',' if !in_double && !in_single => return (&body[..index], &body[index + 1..]),
            _ => {}
        }
    }
    (body, "")
}

// ---------------------------------------------------------------------------
// JSON 内嵌频道
// ---------------------------------------------------------------------------

/// 尝试把 `{"channels":[...]}` 或 `{"lives":[...]}` 转成播放列表。
///
/// 返回 `None` 表示不是可识别的 JSON，调用方可以继续按文本解析。
fn parse_json_playlist(text: &str, default_group: &str) -> Option<LivePlaylist> {
    let value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}').trim()).ok()?;
    let object = value.as_object()?;
    if !object.contains_key("lives") && !object.contains_key("channels") {
        return None;
    }

    let mut out = LivePlaylist::default();

    if let Some(epg) = non_empty(json_string(object.get("epg"))) {
        out.epg = epg;
    }

    // 顶层 channels。
    collect_json_channels(object, default_group, &mut out);

    // lives 数组里可能还有嵌套的 channels。
    if let Some(lives) = object.get("lives").and_then(|v| v.as_array()) {
        for item in lives {
            match item {
                Value::Object(map) => {
                    let item_name = json_string(map.get("name"));
                    let group = if item_name.is_empty() {
                        default_group
                    } else {
                        item_name.as_str()
                    };
                    if out.epg.is_empty() {
                        if let Some(epg) = non_empty(json_string(map.get("epg"))) {
                            out.epg = epg;
                        }
                    }
                    collect_json_channels(map, group, &mut out);
                }
                Value::String(content) => {
                    let parsed = parse_auto(content, default_group);
                    merge_playlist(&mut out, &parsed, None);
                }
                _ => {}
            }
        }
    }

    Some(out)
}

/// 读取一个对象里的 `channels` 字段。既支持对象数组，也支持字符串数组/多行文本。
fn collect_json_channels(
    map: &serde_json::Map<String, Value>,
    default_group: &str,
    out: &mut LivePlaylist,
) {
    let Some(channels) = map.get("channels") else {
        return;
    };

    match channels {
        Value::Array(items) => {
            // 连续字符串按多行文本整体解析，才能保留 `#genre#` 分组上下文。
            let mut text = String::new();
            for item in items {
                match item {
                    Value::String(content) => {
                        if !text.is_empty() {
                            text.push('\n');
                        }
                        text.push_str(content);
                    }
                    Value::Object(channel) => {
                        flush_json_text(&mut text, default_group, out);

                        let mut name = json_string(channel.get("name"));
                        if name.is_empty() {
                            name = json_string(channel.get("tvg-name"));
                        }

                        let mut url = json_string(channel.get("url"));
                        if url.is_empty() {
                            url = json_string(channel.get("urls"));
                        }

                        let mut group = json_string(channel.get("group"));
                        if group.is_empty() {
                            group = json_string(channel.get("group-title"));
                        }
                        if group.is_empty() {
                            group = json_string(channel.get("tvg-group"));
                        }
                        if group.is_empty() {
                            group = default_group.to_string();
                        }

                        let mut logo = json_string(channel.get("logo"));
                        if logo.is_empty() {
                            logo = json_string(channel.get("tvg-logo"));
                        }
                        if logo.is_empty() {
                            logo = json_string(channel.get("icon"));
                        }

                        add_channel(out, &name, &url, &logo, &group);
                    }
                    _ => {}
                }
            }
            flush_json_text(&mut text, default_group, out);
        }
        Value::String(content) => {
            let parsed = parse_auto(content, default_group);
            merge_playlist(out, &parsed, None);
        }
        _ => {}
    }
}

/// 把累积的 JSON 字符串行按 M3U/TXT 解析并并入结果。
fn flush_json_text(text: &mut String, default_group: &str, out: &mut LivePlaylist) {
    if text.trim().is_empty() {
        text.clear();
        return;
    }
    let parsed = parse_auto(text.as_str(), default_group);
    merge_playlist(out, &parsed, None);
    text.clear();
}

fn json_string(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.trim().to_string(),
        Some(Value::Array(items)) => items
            .iter()
            .find_map(|item| item.as_str())
            .unwrap_or("")
            .trim()
            .to_string(),
        _ => String::new(),
    }
}

fn non_empty(value: String) -> Option<String> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}

// ---------------------------------------------------------------------------
// 本地文件读取
// ---------------------------------------------------------------------------

fn read_local_file(path: &Path) -> Result<String> {
    let bytes =
        std::fs::read(path).with_context(|| format!("读取直播源失败: {}", path.display()))?;
    Ok(decode_text(&bytes))
}

fn file_url_to_path(url: &str) -> Option<PathBuf> {
    if let Ok(parsed) = url::Url::parse(url) {
        if let Ok(path) = parsed.to_file_path() {
            return Some(path);
        }
    }

    // 兜底处理 url crate 在 Windows 上不方便识别的 `file://C:/...` 写法。
    let rest = url
        .strip_prefix("file://")
        .or_else(|| url.strip_prefix("file:"))?;
    let rest = rest.trim();
    if rest.is_empty() {
        return None;
    }

    // `file:///C:/x` 去掉多余的前导斜杠。
    let rest = if rest.starts_with('/') && rest.len() > 2 {
        let bytes = rest.as_bytes();
        if bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
            &rest[1..]
        } else {
            rest
        }
    } else {
        rest
    };

    let decoded = urlencoding::decode(rest)
        .map(|value| value.into_owned())
        .unwrap_or_else(|_| rest.to_string());
    Some(PathBuf::from(decoded))
}

/// 解码本地文件内容，支持 UTF-8 BOM、UTF-16 BOM，并在 UTF-8 失败时尝试 GBK。
fn decode_text(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(&bytes[3..]).into_owned();
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        return decode_utf16(bytes, true, 2);
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        return decode_utf16(bytes, false, 2);
    }

    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => {
            let (text, _, had_errors) = encoding_rs::GBK.decode(bytes);
            if had_errors {
                String::from_utf8_lossy(bytes).into_owned()
            } else {
                text.into_owned()
            }
        }
    }
}

fn decode_utf16(bytes: &[u8], little_endian: bool, skip: usize) -> String {
    let mut units = Vec::with_capacity(bytes.len().saturating_sub(skip) / 2);
    let mut index = skip;
    while index + 1 < bytes.len() {
        let pair = [bytes[index], bytes[index + 1]];
        units.push(if little_endian {
            u16::from_le_bytes(pair)
        } else {
            u16::from_be_bytes(pair)
        });
        index += 2;
    }
    String::from_utf16_lossy(&units)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_m3u_groups_and_attrs() {
        let text = "#EXTM3U x-tvg-url=\"http://epg/x.xml\"\n\
#EXTINF:-1 tvg-logo=\"http://l/1.png\" group-title=\"央视\",CCTV-1\nhttp://x/1.m3u8\n\
#EXTINF:-1 group-title='卫视',湖南卫视\nhttp://x/2.m3u8\n";
        let list = parse_m3u(text, "默认");
        assert_eq!(list.epg, "http://epg/x.xml");
        assert_eq!(list.groups.len(), 2);
        assert_eq!(list.groups[0].name, "央视");
        assert_eq!(list.groups[0].channels[0].name, "CCTV-1");
        assert_eq!(list.groups[1].channels[0].name, "湖南卫视");
    }

    #[test]
    fn parses_txt_genre() {
        let text = "央视频道,#genre#\nCCTV-1,http://x/1.m3u8\nCCTV-2,http://x/2.m3u8\n\
卫视频道,#genre#\n湖南卫视,http://x/3.m3u8\n";
        let list = parse_txt(text);
        assert_eq!(list.groups.len(), 2);
        assert_eq!(list.groups[0].channels.len(), 2);
        assert_eq!(list.groups[1].name, "卫视频道");
        assert_eq!(list.groups[1].channels[0].url, "http://x/3.m3u8");
    }

    #[test]
    fn txt_detects_m3u() {
        let list = parse_txt("#EXTM3U\n#EXTINF:-1,Test\nhttp://x/1.m3u8\n");
        assert_eq!(list.groups.len(), 1);
        assert_eq!(list.groups[0].channels[0].name, "Test");
    }
}
