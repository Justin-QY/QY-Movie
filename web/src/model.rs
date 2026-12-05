//! Shared data model for QY Movie for Windows.
//!
//! The JSON field names follow the TVBox / AVBox ("catvod") configuration and
//! CMS API conventions so that existing source configurations can be reused.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type Headers = HashMap<String, String>;

fn default_true() -> bool {
    true
}

/// One "site" inside a TVBox JSON config (`sites[]`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Site {
    pub key: String,
    pub name: String,
    pub api: String,
    /// 0 = XML CMS, 1 = JSON CMS, 3 = spider (unsupported on desktop),
    /// 4 = extended JSON CMS.
    #[serde(rename = "type")]
    pub kind: i32,
    pub searchable: bool,
    pub quick_search: bool,
    pub filterable: bool,
    pub changeable: bool,
    /// `playUrl` in the config.
    pub play_url: String,
    pub ext: String,
    pub jar: String,
    /// `playerType` in the config.
    pub player_type: i32,
    pub categories: Vec<String>,
    pub header: Headers,
    pub hide: bool,
    pub icon: String,
    pub style: String,
    pub timeout: u64,
    pub indexs: i32,
}

impl Default for Site {
    fn default() -> Self {
        Self {
            key: String::new(),
            name: String::new(),
            api: String::new(),
            kind: 0,
            searchable: true,
            quick_search: true,
            filterable: true,
            changeable: true,
            play_url: String::new(),
            ext: String::new(),
            jar: String::new(),
            player_type: -1,
            categories: Vec::new(),
            header: Headers::new(),
            hide: false,
            icon: String::new(),
            style: String::new(),
            timeout: 0,
            indexs: 0,
        }
    }
}

impl Site {
    pub fn is_supported(&self) -> bool {
        matches!(self.kind, 0 | 1 | 4)
    }

    pub fn kind_label(&self) -> &'static str {
        match self.kind {
            0 => "XML",
            1 => "JSON",
            3 => "Spider",
            4 => "JSON+",
            _ => "未知",
        }
    }
}

/// A playback line ("flag") such as `m3u8`, `qq`, `youku`, ...
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct PlayFlag {
    pub name: String,
    pub episodes: Vec<Episode>,
}

/// One episode inside a playback line.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Episode {
    pub name: String,
    pub url: String,
}

/// A VOD item. Used by lists, detail pages, history and favourites.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Vod {
    pub id: String,
    pub name: String,
    pub pic: String,
    pub note: String,
    pub year: String,
    pub area: String,
    /// `type_name`, genre text.
    pub kind: String,
    pub actor: String,
    pub director: String,
    pub desc: String,
    pub source_key: String,
    pub source_name: String,
    pub play_flags: Vec<PlayFlag>,
    pub updated: i64,
}

impl Vod {
    pub fn is_playable(&self) -> bool {
        self.play_flags.iter().any(|f| !f.episodes.is_empty())
    }

    pub fn key(&self) -> String {
        format!("{}::{}", self.source_key, self.id)
    }

    pub fn main_episodes(&self) -> &[Episode] {
        self.play_flags
            .first()
            .map(|f| f.episodes.as_slice())
            .unwrap_or(&[])
    }
}

/// A filter group for a category (TVBox `filters` extension).
#[derive(Clone, Debug, Default)]
pub struct FilterGroup {
    pub key: String,
    pub name: String,
    /// (value, display name)
    pub values: Vec<(String, String)>,
}

/// A home page category.
#[derive(Clone, Debug, Default)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub filters: Vec<FilterGroup>,
    /// Currently selected filter values (key -> value).
    pub selected: HashMap<String, String>,
}

/// An aggregated page of VOD items.
#[derive(Clone, Debug, Default)]
pub struct VodPage {
    pub items: Vec<Vod>,
    pub page: i64,
    pub page_count: i64,
    pub total: i64,
    pub has_more: bool,
}

/// One parser from the config (`parses[]`), used to resolve episode web pages
/// into direct video URLs.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Parse {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: i32,
    pub url: String,
    #[serde(default)]
    pub ext: serde_json::Value,
}

impl Parse {
    /// Flags this parser is responsible for, from `ext.flag`.
    pub fn flags(&self) -> Vec<String> {
        self.ext
            .get("flag")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str())
                    .map(|s| s.to_string())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn header(&self) -> Headers {
        let mut out = Headers::new();
        if let Some(h) = self.ext.get("header").and_then(|v| v.as_object()) {
            for (k, v) in h {
                if let Some(s) = v.as_str() {
                    out.insert(k.clone(), s.to_string());
                }
            }
        }
        out
    }

    pub fn label(&self) -> String {
        match self.kind {
            0 => "嗅探",
            1 => "JSON",
            2 => "并发",
            4 => "混合",
            _ => "解析",
        }
        .to_string()
    }
}

/// A live TV configuration entry (`lives[]`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LiveEntry {
    pub name: String,
    pub url: String,
    pub epg: String,
    pub logo: String,
    #[serde(rename = "playerType")]
    pub player_type: i32,
    /// Optional group whitelist (`groups`).
    pub groups: Vec<String>,
    /// Some configs embed the playlist directly in `channels`.
    pub channels: Vec<String>,
}

/// One live channel.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LiveChannel {
    pub name: String,
    pub url: String,
    pub logo: String,
    pub group: String,
    pub epg: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LiveGroup {
    pub name: String,
    pub channels: Vec<LiveChannel>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LivePlaylist {
    pub groups: Vec<LiveGroup>,
    pub epg: String,
}

/// A configuration line shown in the settings page.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ConfigLine {
    pub name: String,
    pub url: String,
}

/// Fully parsed TVBox config.
#[derive(Clone, Debug, Default)]
pub struct ParsedConfig {
    pub sites: Vec<Site>,
    pub parses: Vec<Parse>,
    pub lives: Vec<LiveEntry>,
    pub hosts: HashMap<String, String>,
    pub ads: Vec<String>,
    pub rules: Vec<serde_json::Value>,
    pub logo: String,
    pub spider: String,
    pub raw: String,
    pub source_url: String,
    /// If the document was an API depot (`urls[]`), these are its entries.
    pub depot: Vec<ConfigLine>,
}

impl ParsedConfig {
    pub fn visible_sites(&self) -> Vec<&Site> {
        self.sites.iter().filter(|s| !s.hide).collect()
    }

    pub fn site(&self, key: &str) -> Option<&Site> {
        self.sites.iter().find(|s| s.key == key)
    }
}

/// A history record, persisted between launches.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub vod: Vod,
    pub flag_index: usize,
    pub episode_index: usize,
    pub position: f64,
    pub duration: f64,
    pub updated: i64,
}

impl HistoryEntry {
    pub fn episode(&self) -> Option<&Episode> {
        self.vod
            .play_flags
            .get(self.flag_index)
            .and_then(|f| f.episodes.get(self.episode_index))
    }

    pub fn percent(&self) -> f32 {
        if self.duration <= 0.0 {
            0.0
        } else {
            (self.position / self.duration).clamp(0.0, 1.0) as f32
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Favorite {
    pub vod: Vod,
    pub added: i64,
}

/// Persisted user settings.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedSettings {
    pub config_lines: Vec<ConfigLine>,
    pub active_url: String,
    /// Custom mpv executable path. Empty = auto detect.
    pub player_path: String,
    pub extra_mpv_args: String,
    /// "system" | "dark" | "light"
    pub theme: String,
    pub concurrency: usize,
    pub auto_resume: bool,
    pub ua: String,
    pub volume: f64,
    pub last_site: String,
    pub custom_font: String,
    /// "auto" | "mpv" | "browser"
    pub player_backend: String,
    /// Automatically play the next episode when the current one ends.
    pub auto_next: bool,
    /// HTTP timeout in seconds for source requests.
    pub timeout_secs: u64,
    /// Optional HTTP proxy, e.g. `http://127.0.0.1:7890`.
    pub proxy: String,
    /// Do not write history / search history.
    pub incognito: bool,
    /// Maximum number of history entries kept.
    pub history_limit: usize,
}

impl Default for SavedSettings {
    fn default() -> Self {
        Self {
            config_lines: Vec::new(),
            active_url: String::new(),
            player_path: String::new(),
            extra_mpv_args: String::new(),
            theme: "light".to_string(),
            concurrency: 8,
            auto_resume: true,
            ua: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".to_string(),
            volume: 80.0,
            last_site: String::new(),
            custom_font: String::new(),
            player_backend: "auto".to_string(),
            auto_next: true,
            timeout_secs: 25,
            proxy: String::new(),
            incognito: false,
            history_limit: 300,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StoreData {
    pub settings: SavedSettings,
    pub favorites: Vec<Favorite>,
    pub history: Vec<HistoryEntry>,
    pub search_history: Vec<String>,
}

/// Search result group per site.
#[derive(Clone, Debug, Default)]
pub struct SearchGroup {
    pub source_key: String,
    pub source_name: String,
    pub items: Vec<Vod>,
    pub error: Option<String>,
}

/// Parsed (resolved) playback target.
#[derive(Clone, Debug, Default)]
pub struct PlayTarget {
    /// Direct media URL. Empty when only a browser page is available.
    pub url: String,
    pub headers: Headers,
    /// Web page that has to be opened in a browser (web parser / no direct URL).
    pub page_url: String,
    pub parse_name: String,
    /// True when the target is a web page rather than a media URL.
    pub is_page: bool,
    pub is_audio_only: bool,
}
