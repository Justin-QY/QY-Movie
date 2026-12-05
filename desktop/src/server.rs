//! Self-hosted web version of QY MOVIE.
//!
//! Run `qy-movie-server --port 8090 --token <secret>` on a Windows/Linux host
//! and put it behind Caddy/Nginx (or Cloudflare Tunnel) for domain access.

use crate::config::{self, ConfigDoc};
use crate::live::LiveClient;
use crate::model::{Category, ConfigLine, Favorite, Headers, HistoryEntry, ParsedConfig, Site};
use crate::net::HttpClient;
use crate::source::SourceClient;
use crate::util::{is_media_url, resolve_url};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

const DEFAULT_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

/// 最多保留的历史条目数，超出后丢弃最久未观看的。
const HISTORY_LIMIT: usize = 200;
/// 最多保留的收藏数。
const FAVORITE_LIMIT: usize = 1000;

struct WebData {
    sources: Vec<ConfigLine>,
    active: String,
    cfg: ParsedConfig,
    error: Option<String>,
    favorites: Vec<Favorite>,
    history: Vec<HistoryEntry>,
}

struct WebState {
    http: HttpClient,
    blocking: reqwest::blocking::Client,
    rt: tokio::runtime::Runtime,
    token: String,
    data: Mutex<WebData>,
    store_path: PathBuf,
    library_path: PathBuf,
}

#[derive(Serialize, Deserialize, Default)]
struct Persist {
    sources: Vec<ConfigLine>,
    active: String,
}

/// 收藏与观看历史，单独存放在 `library.json`。
#[derive(Serialize, Deserialize, Default)]
struct Library {
    #[serde(default)]
    favorites: Vec<Favorite>,
    #[serde(default)]
    history: Vec<HistoryEntry>,
}

fn main_usage() {
    println!(
        "QY for WEB {}\n\n\
         Usage: qy-movie-server [--host 0.0.0.0] [--port 8090] [--token SECRET]\n\
         \n\
         Environment: QY_HOST, QY_PORT, QY_TOKEN, QY_DATA_DIR\n\
         Bind 0.0.0.0 (default) so phones and other computers can open it in a browser.\n\
         Set QY_TOKEN to require a login token. Without it the site is public.\n",
        env!("CARGO_PKG_VERSION")
    );
}

/// 取本机在局域网里的 IPv4 地址（不产生真实流量）。
fn local_ip() -> Option<std::net::IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok().map(|addr| addr.ip())
}

#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub token: String,
    pub data_dir: PathBuf,
}

pub fn run() -> anyhow::Result<()> {
    let mut host = std::env::var("QY_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let mut port: u16 = std::env::var("QY_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8090);
    let mut token = std::env::var("QY_TOKEN").unwrap_or_default();
    let mut data_dir = std::env::var("QY_DATA_DIR").unwrap_or_else(|_| "web-data".to_string());

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--host" => host = args.next().unwrap_or(host),
            "--port" => {
                port = args
                    .next()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(port);
            }
            "--token" => token = args.next().unwrap_or_default(),
            "--data-dir" => data_dir = args.next().unwrap_or(data_dir),
            "-h" | "--help" => {
                main_usage();
                return Ok(());
            }
            _ => {}
        }
    }

    run_with(ServerConfig {
        host,
        port,
        token,
        data_dir: PathBuf::from(data_dir),
    })
}

pub fn run_with(config: ServerConfig) -> anyhow::Result<()> {
    let ServerConfig {
        host,
        port,
        token,
        data_dir,
    } = config;
    std::fs::create_dir_all(&data_dir)?;
    let store_path = data_dir.join("sources.json");
    let persist: Persist = std::fs::read_to_string(&store_path)
        .ok()
        .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();
    let library_path = data_dir.join("library.json");
    let library: Library = std::fs::read_to_string(&library_path)
        .ok()
        .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();

    let http = HttpClient::with_options(
        DEFAULT_UA,
        "",
        30,
    )?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()?;
    let blocking = reqwest::blocking::Client::builder()
        .user_agent(DEFAULT_UA)
        .connect_timeout(std::time::Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::limited(10))
        .no_gzip()
        .no_brotli()
        .no_deflate()
        .build()?;

    let active = if !persist.active.is_empty() {
        persist.active.clone()
    } else {
        persist.sources.first().map(|s| s.url.clone()).unwrap_or_default()
    };

    let state = Arc::new(WebState {
        http,
        blocking,
        rt,
        token: token.clone(),
        data: Mutex::new(WebData {
            sources: persist.sources,
            active,
            cfg: ParsedConfig::default(),
            error: None,
            favorites: library.favorites,
            history: library.history,
        }),
        store_path,
        library_path,
    });

    {
        let active = lock_data(&state).active.clone();
        if !active.is_empty() {
            if let Err(err) = runtime_load(&state, &active) {
                let mut d = lock_data(&state);
                d.error = Some(format!("{err:#}"));
                eprintln!("initial config load failed: {err:#}");
            }
        }
    }

    let server = Server::http((host.as_str(), port))
        .map_err(|e| anyhow::anyhow!("无法监听 {}:{}: {}", host, port, e))?;

    let query = if token.is_empty() {
        String::new()
    } else {
        format!("?token={}", token)
    };
    println!("QY for WEB {} is running", env!("CARGO_PKG_VERSION"));
    println!("  Local:   http://127.0.0.1:{}/{}", port, query);
    if host == "0.0.0.0" || host == "::" {
        if let Some(ip) = local_ip() {
            println!("  LAN:     http://{}:{}/{}", ip, port, query);
            println!("  手机 / 平板 / 其他电脑连同一个 Wi-Fi，用上面的 LAN 地址打开即可。");
        }
    } else {
        println!("  监听地址: {}（只允许本机访问；要让其他设备打开请用 --host 0.0.0.0）", host);
    }
    if token.is_empty() {
        println!("WARNING: no --token set, the site is public. Set a token before exposing it to the internet.");
    } else {
        println!("Access token is required (X-QY-Token or ?token=).");
    }
    println!("Data directory: {}", data_dir.display());

    #[cfg(windows)]
    if std::env::var("QY_OPEN").is_ok() {
        let url = format!("http://127.0.0.1:{}/{}", port, query);
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn();
    }

    for request in server.incoming_requests() {
        let state = state.clone();
        thread::spawn(move || {
            if let Err(err) = handle(request, state) {
                eprintln!("request error: {err:#}");
            }
        });
    }
    Ok(())
}

fn lock_data(state: &WebState) -> std::sync::MutexGuard<'_, WebData> {
    state
        .data
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn save_persist(state: &WebState) {
    let (sources, active) = {
        let d = lock_data(state);
        (d.sources.clone(), d.active.clone())
    };
    write_json_atomic(&state.store_path, &Persist { sources, active });
}

fn save_library(state: &WebState) {
    let library = {
        let d = lock_data(state);
        Library {
            favorites: d.favorites.clone(),
            history: d.history.clone(),
        }
    };
    write_json_atomic(&state.library_path, &library);
}

/// 先写临时文件再改名，避免播放进度频繁写入时把文件写坏。
fn write_json_atomic<T: Serialize>(path: &Path, value: &T) {
    let Ok(text) = serde_json::to_string_pretty(value) else {
        return;
    };
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

fn library_json(state: &WebState) -> Value {
    let d = lock_data(state);
    json!({
        "favorites": d.favorites,
        "history": d.history,
    })
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn body_str(body: &Value, key: &str) -> String {
    body.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn body_f64(body: &Value, key: &str) -> f64 {
    body.get(key).and_then(|v| v.as_f64()).unwrap_or(0.0)
}

fn body_usize(body: &Value, key: &str) -> usize {
    body.get(key).and_then(|v| v.as_u64()).unwrap_or(0) as usize
}

fn runtime_load(state: &WebState, url: &str) -> anyhow::Result<()> {
    let mut current = url.to_string();
    let mut extra_sources = Vec::new();
    let mut cfg = None;
    for _ in 0..4 {
        let doc = state.rt.block_on(config::load_config(&current, &state.http))?;
        match doc {
            ConfigDoc::Sites(c) => {
                cfg = Some(c);
                break;
            }
            ConfigDoc::Depot(lines) => {
                for line in lines {
                    if !extra_sources.iter().any(|x: &ConfigLine| x.url == line.url) {
                        extra_sources.push(line.clone());
                    }
                }
                let Some(next) = extra_sources
                    .iter()
                    .find(|l| l.url != current)
                    .or_else(|| extra_sources.first())
                    .cloned()
                else {
                    anyhow::bail!("接口仓库里没有可用配置");
                };
                current = next.url;
            }
        }
    }
    let cfg = cfg.ok_or_else(|| anyhow::anyhow!("配置加载失败或嵌套过深"))?;
    if cfg.sites.is_empty() && cfg.lives.is_empty() {
        anyhow::bail!("配置中没有站点（sites）或直播源（lives）");
    }

    {
        let mut d = lock_data(state);
        for line in extra_sources {
            if !d.sources.iter().any(|x| x.url == line.url) {
                d.sources.push(line);
            }
        }
        if !d.sources.iter().any(|x| x.url == current) {
            d.sources.push(ConfigLine {
                name: "当前源".to_string(),
                url: current.clone(),
            });
        }
        d.active = current.clone();
        d.cfg = cfg;
        d.error = None;
    }
    save_persist(state);
    Ok(())
}

fn state_json(state: &WebState) -> Value {
    let d = lock_data(state);
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "token_required": !state.token.is_empty(),
        "sources": d.sources.iter().map(|s| json!({
            "name": s.name,
            "url": s.url,
            "active": s.url == d.active,
        })).collect::<Vec<_>>(),
        "active": d.active,
        "sites": d.cfg.sites.iter().filter(|s| !s.hide).map(|s| json!({
            "key": s.key,
            "name": s.name,
            "kind": s.kind,
            "supported": s.is_supported(),
            "searchable": s.searchable,
            "icon": s.icon,
        })).collect::<Vec<_>>(),
        "error": d.error,
    })
}

fn authorized(state: &WebState, request: &Request, params: &HashMap<String, String>) -> bool {
    if state.token.is_empty() {
        return true;
    }
    if params.get("token").map(|t| t == &state.token).unwrap_or(false) {
        return true;
    }
    request.headers().iter().any(|h| {
        h.field.equiv("X-QY-Token") && h.value.as_str() == state.token
    })
}

fn json_response(status: u16, value: &Value) -> Response<std::io::Cursor<Vec<u8>>> {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{\"error\":\"json\"}".to_vec());
    Response::from_data(body)
        .with_status_code(StatusCode(status))
        .with_header(header("Content-Type", "application/json; charset=utf-8"))
        .with_header(header("Cache-Control", "no-store"))
}

fn text_response(status: u16, text: &str, mime: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    Response::from_string(text)
        .with_status_code(StatusCode(status))
        .with_header(header("Content-Type", mime))
}

fn bytes_response(status: u16, bytes: Vec<u8>, mime: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    Response::from_data(bytes)
        .with_status_code(StatusCode(status))
        .with_header(header("Content-Type", mime))
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("valid header")
}

fn body_string(request: &mut Request) -> String {
    let mut text = String::new();
    let _ = request.as_reader().read_to_string(&mut text);
    text
}

fn parse_json_body(request: &mut Request) -> Option<Value> {
    let text = body_string(request);
    serde_json::from_str(&text).ok()
}

fn site_and_cfg(state: &WebState, key: &str) -> Option<(Site, ParsedConfig)> {
    let d = lock_data(state);
    d.cfg.site(key).cloned().map(|s| (s, d.cfg.clone()))
}

fn handle(mut request: Request, state: Arc<WebState>) -> anyhow::Result<()> {
    let parsed = url::Url::parse(&format!("http://localhost{}", request.url()))
        .map_err(|e| anyhow::anyhow!("bad url: {e}"))?;
    let path = parsed.path().to_string();
    let params: HashMap<String, String> = parsed
        .query_pairs()
        .into_owned()
        .collect();

    match path.as_str() {
        "/" | "/index.html" => {
            let body = include_str!("../ui/index.html");
            return Ok(request.respond(text_response(200, body, "text/html; charset=utf-8"))?);
        }
        "/style.css" => {
            let body = include_str!("../ui/style.css");
            return Ok(request.respond(text_response(200, body, "text/css; charset=utf-8"))?);
        }
        "/app.js" => {
            let body = include_str!("../ui/app.js");
            return Ok(request.respond(text_response(
                200,
                body,
                "application/javascript; charset=utf-8",
            ))?);
        }
        "/hls.min.js" => {
            return Ok(request.respond(bytes_response(
                200,
                include_bytes!("../ui/hls.min.js").to_vec(),
                "application/javascript; charset=utf-8",
            ))?);
        }
        "/assets/icon.png" => {
            return Ok(request.respond(bytes_response(
                200,
                include_bytes!("../ui/icon.png").to_vec(),
                "image/png",
            ))?);
        }
        "/favicon.ico" => {
            return Ok(request.respond(bytes_response(
                200,
                include_bytes!("../ui/icon.png").to_vec(),
                "image/png",
            ))?);
        }
        _ => {}
    }

    if !authorized(&state, &request, &params) {
        return Ok(request.respond(json_response(401, &json!({"error":"token required"})))?);
    }

    match (request.method().clone(), path.as_str()) {
        (Method::Get, "/api/state") => {
            Ok(request.respond(json_response(200, &state_json(&state)))?)
        }
        (Method::Post, "/api/sources") => {
            let Some(body) = parse_json_body(&mut request) else {
                return Ok(request.respond(json_response(400, &json!({"error":"invalid json"})))?);
            };
            let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
            let url = body.get("url").and_then(|v| v.as_str()).unwrap_or("").trim();
            if url.is_empty() {
                return Ok(request.respond(json_response(400, &json!({"error":"url required"})))?);
            }
            let switch = body.get("switch").and_then(|v| v.as_bool()).unwrap_or(true);
            {
                let mut d = lock_data(&state);
                if !d.sources.iter().any(|s| s.url == url) {
                    d.sources.push(ConfigLine {
                        name: if name.is_empty() { url.to_string() } else { name.to_string() },
                        url: url.to_string(),
                    });
                }
            }
            if switch {
                if let Err(e) = runtime_load(&state, url) {
                    let mut d = lock_data(&state);
                    d.error = Some(format!("{e:#}"));
                }
            } else {
                save_persist(&state);
            }
            Ok(request.respond(json_response(200, &state_json(&state)))?)
        }
        (Method::Post, "/api/sources/switch") => {
            let Some(body) = parse_json_body(&mut request) else {
                return Ok(request.respond(json_response(400, &json!({"error":"invalid json"})))?);
            };
            let url = body.get("url").and_then(|v| v.as_str()).unwrap_or("").trim();
            if url.is_empty() {
                return Ok(request.respond(json_response(400, &json!({"error":"url required"})))?);
            }
            if let Err(e) = runtime_load(&state, url) {
                let mut d = lock_data(&state);
                d.error = Some(format!("{e:#}"));
            }
            Ok(request.respond(json_response(200, &state_json(&state)))?)
        }
        (Method::Post, "/api/sources/delete") => {
            let Some(body) = parse_json_body(&mut request) else {
                return Ok(request.respond(json_response(400, &json!({"error":"invalid json"})))?);
            };
            let url = body.get("url").and_then(|v| v.as_str()).unwrap_or("").trim();
            let (active_removed, next) = {
                let mut d = lock_data(&state);
                d.sources.retain(|s| s.url != url);
                let active_removed = d.active == url;
                let next = d.sources.first().map(|s| s.url.clone()).unwrap_or_default();
                (active_removed, next)
            };
            if active_removed {
                if next.is_empty() {
                    let mut d = lock_data(&state);
                    d.active.clear();
                    d.cfg = ParsedConfig::default();
                    d.error = None;
                } else if let Err(e) = runtime_load(&state, &next) {
                    let mut d = lock_data(&state);
                    d.error = Some(format!("{e:#}"));
                }
            } else {
                save_persist(&state);
            }
            Ok(request.respond(json_response(200, &state_json(&state)))?)
        }
        (Method::Post, "/api/reload") => {
            let url = {
                let d = lock_data(&state);
                if d.active.is_empty() {
                    d.sources.first().map(|s| s.url.clone()).unwrap_or_default()
                } else {
                    d.active.clone()
                }
            };
            if url.is_empty() {
                return Ok(request.respond(json_response(400, &json!({"error":"no source"})))?);
            }
            if let Err(e) = runtime_load(&state, &url) {
                let mut d = lock_data(&state);
                d.error = Some(format!("{e:#}"));
            }
            Ok(request.respond(json_response(200, &state_json(&state)))?)
        }
        (Method::Get, "/api/home") => {
            let key = params.get("site").cloned().unwrap_or_default();
            let Some((site, _cfg)) = site_and_cfg(&state, &key) else {
                return Ok(request.respond(json_response(404, &json!({"error":"site not found"})))?);
            };
            if !site.is_supported() {
                return Ok(request.respond(json_response(
                    400,
                    &json!({"error":"Spider 类型站点暂不支持"}),
                ))?);
            }
            match state
                .rt
                .block_on(SourceClient::new(state.http.clone()).sort(&site))
            {
                Ok((cats, recs)) => {
                    let body = json!({
                        "categories": categories_json(&cats),
                        "recs": recs,
                        "site": { "key": site.key, "name": site.name, "kind": site.kind },
                    });
                    Ok(request.respond(json_response(200, &body))?)
                }
                Err(e) => Ok(request.respond(json_response(
                    502,
                    &json!({"error":format!("{e:#}")}),
                ))?),
            }
        }
        (Method::Get, "/api/list") => {
            let key = params.get("site").cloned().unwrap_or_default();
            let cat_id = params.get("cat").cloned().unwrap_or_default();
            let page: i64 = params.get("page").and_then(|p| p.parse().ok()).unwrap_or(1);
            let selected: HashMap<String, String> = params
                .get("filters")
                .and_then(|f| serde_json::from_str(f).ok())
                .unwrap_or_default();
            let Some((site, _)) = site_and_cfg(&state, &key) else {
                return Ok(request.respond(json_response(404, &json!({"error":"site not found"})))?);
            };
            let category = Category {
                id: cat_id,
                name: String::new(),
                filters: Vec::new(),
                selected,
            };
            match state.rt.block_on(
                SourceClient::new(state.http.clone()).list(&site, &category, page),
            ) {
                Ok(page) => {
                    let body = json!({
                        "items": page.items,
                        "page": page.page,
                        "page_count": page.page_count,
                        "total": page.total,
                        "has_more": page.has_more,
                    });
                    Ok(request.respond(json_response(200, &body))?)
                }
                Err(e) => Ok(request.respond(json_response(
                    502,
                    &json!({"error":format!("{e:#}")}),
                ))?),
            }
        }
        (Method::Get, "/api/detail") => {
            let key = params.get("site").cloned().unwrap_or_default();
            let id = params.get("id").cloned().unwrap_or_default();
            let Some((site, _)) = site_and_cfg(&state, &key) else {
                return Ok(request.respond(json_response(404, &json!({"error":"site not found"})))?);
            };
            match state
                .rt
                .block_on(SourceClient::new(state.http.clone()).detail(&site, &id))
            {
                Ok(Some(vod)) => {
                    Ok(request.respond(json_response(200, &json!({"vod":vod})))?)
                }
                Ok(None) => Ok(request.respond(json_response(404, &json!({"error":"not found"})))?),
                Err(e) => Ok(request.respond(json_response(
                    502,
                    &json!({"error":format!("{e:#}")}),
                ))?),
            }
        }
        (Method::Get, "/api/search") => {
            let keyword = params.get("q").cloned().unwrap_or_default();
            if keyword.trim().is_empty() {
                return Ok(request.respond(json_response(200, &json!({"groups":[],"errors":[]})))?);
            }
            let sites: Vec<Site> = {
                let d = lock_data(&state);
                d.cfg
                    .sites
                    .iter()
                    .filter(|s| !s.hide && s.searchable && s.is_supported())
                    .cloned()
                    .collect()
            };
            let http = state.http.clone();
            let result = state.rt.block_on(async move {
                let mut set = tokio::task::JoinSet::new();
                for site in sites {
                    let http = http.clone();
                    let kw = keyword.clone();
                    set.spawn(async move {
                        let client = SourceClient::new(http);
                        let mut res = client.search(&site, &kw).await;
                        if let Ok(items) = res.as_mut() {
                            client.enrich_pics(&site, items).await;
                        }
                        (site, res)
                    });
                }
                let mut groups = Vec::new();
                let mut errors = Vec::new();
                while let Some(joined) = set.join_next().await {
                    match joined {
                        Ok((site, Ok(items))) => groups.push(json!({
                            "source_key": site.key,
                            "source_name": site.name,
                            "items": items,
                            "error": Value::Null,
                        })),
                        Ok((site, Err(e))) => {
                            errors.push(format!("{}: {e:#}", site.name));
                        }
                        Err(e) => errors.push(format!("task: {e}")),
                    }
                }
                (groups, errors)
            });
            Ok(request.respond(json_response(
                200,
                &json!({"groups": result.0, "errors": result.1}),
            ))?)
        }
        (Method::Get, "/api/live") => {
            let sources = {
                let d = lock_data(&state);
                d.cfg
                    .lives
                    .iter()
                    .enumerate()
                    .map(|(i, l)| json!({"index":i,"name":l.name}))
                    .collect::<Vec<_>>()
            };
            Ok(request.respond(json_response(200, &json!({"sources":sources})))?)
        }
        (Method::Get, "/api/live/load") => {
            let index: usize = params.get("index").and_then(|p| p.parse().ok()).unwrap_or(0);
            let entry = {
                let d = lock_data(&state);
                d.cfg.lives.get(index).cloned()
            };
            let Some(entry) = entry else {
                return Ok(request.respond(json_response(404, &json!({"error":"live source not found"})))?);
            };
            match state
                .rt
                .block_on(LiveClient::new(state.http.clone()).load(&entry))
            {
                Ok(playlist) => {
                    let body = json!({
                        "groups": playlist.groups,
                        "epg": playlist.epg,
                    });
                    Ok(request.respond(json_response(200, &body))?)
                }
                Err(e) => Ok(request.respond(json_response(
                    502,
                    &json!({"error":format!("{e:#}")}),
                ))?),
            }
        }
        (Method::Get, "/api/resolve") => {
            let key = params.get("site").cloned().unwrap_or_default();
            let flag = params.get("flag").cloned().unwrap_or_default();
            let url = params.get("url").cloned().unwrap_or_default();
            let Some((site, cfg)) = site_and_cfg(&state, &key) else {
                return Ok(request.respond(json_response(404, &json!({"error":"site not found"})))?);
            };
            match state.rt.block_on(
                SourceClient::new(state.http.clone()).resolve_play(
                    &site,
                    &cfg.parses,
                    &flag,
                    &url,
                ),
            ) {
                Ok(target) => {
                    let headers_json = serde_json::to_string(&target.headers).unwrap_or_default();
                    let headers_b64 = URL_SAFE_NO_PAD.encode(headers_json.as_bytes());
                    let body = json!({
                        "is_page": target.is_page,
                        "url": target.url,
                        "page_url": target.page_url,
                        "headers": target.headers,
                        "headers_b64": headers_b64,
                        "parse_name": target.parse_name,
                    });
                    Ok(request.respond(json_response(200, &body))?)
                }
                Err(e) => Ok(request.respond(json_response(
                    502,
                    &json!({"error":format!("{e:#}")}),
                ))?),
            }
        }
        (Method::Get, "/api/library") => {
            Ok(request.respond(json_response(200, &library_json(&state)))?)
        }
        (Method::Post, "/api/favorites/add") => {
            let Some(body) = parse_json_body(&mut request) else {
                return Ok(request.respond(json_response(400, &json!({"error":"invalid json"})))?);
            };
            let id = body_str(&body, "id");
            let source_key = body_str(&body, "source_key");
            if id.is_empty() || source_key.is_empty() {
                return Ok(request.respond(json_response(
                    400,
                    &json!({"error":"id and source_key required"}),
                ))?);
            }
            let entry = Favorite {
                id,
                source_key,
                source_name: body_str(&body, "source_name"),
                name: body_str(&body, "name"),
                pic: body_str(&body, "pic"),
                note: body_str(&body, "note"),
                added: now_ms(),
            };
            {
                let mut d = lock_data(&state);
                let key = entry.key();
                if let Some(pos) = d.favorites.iter().position(|f| f.key() == key) {
                    // 已收藏：只刷新展示信息，保留原来的收藏时间
                    let existing = &mut d.favorites[pos];
                    existing.source_name = entry.source_name;
                    existing.name = entry.name;
                    existing.pic = entry.pic;
                    existing.note = entry.note;
                } else {
                    d.favorites.insert(0, entry);
                    d.favorites.truncate(FAVORITE_LIMIT);
                }
            }
            save_library(&state);
            Ok(request.respond(json_response(200, &library_json(&state)))?)
        }
        (Method::Post, "/api/favorites/remove") => {
            let Some(body) = parse_json_body(&mut request) else {
                return Ok(request.respond(json_response(400, &json!({"error":"invalid json"})))?);
            };
            let id = body_str(&body, "id");
            let source_key = body_str(&body, "source_key");
            {
                let mut d = lock_data(&state);
                d.favorites
                    .retain(|f| !(f.id == id && f.source_key == source_key));
            }
            save_library(&state);
            Ok(request.respond(json_response(200, &library_json(&state)))?)
        }
        (Method::Post, "/api/favorites/clear") => {
            {
                let mut d = lock_data(&state);
                d.favorites.clear();
            }
            save_library(&state);
            Ok(request.respond(json_response(200, &library_json(&state)))?)
        }
        (Method::Post, "/api/history/add") => {
            let Some(body) = parse_json_body(&mut request) else {
                return Ok(request.respond(json_response(400, &json!({"error":"invalid json"})))?);
            };
            let id = body_str(&body, "id");
            let source_key = body_str(&body, "source_key");
            if id.is_empty() || source_key.is_empty() {
                return Ok(request.respond(json_response(
                    400,
                    &json!({"error":"id and source_key required"}),
                ))?);
            }
            let duration = body_f64(&body, "duration").max(0.0);
            let mut position = body_f64(&body, "position").max(0.0);
            if duration > 0.0 && position > duration {
                position = duration;
            }
            let entry = HistoryEntry {
                id,
                source_key,
                source_name: body_str(&body, "source_name"),
                name: body_str(&body, "name"),
                pic: body_str(&body, "pic"),
                note: body_str(&body, "note"),
                flag: body_str(&body, "flag"),
                episode: body_str(&body, "episode"),
                episode_index: body_usize(&body, "episode_index"),
                position,
                duration,
                updated: now_ms(),
            };
            {
                let mut d = lock_data(&state);
                // 同一影片只保留一条，并置顶
                let key = entry.key();
                d.history.retain(|h| h.key() != key);
                d.history.insert(0, entry);
                d.history.truncate(HISTORY_LIMIT);
            }
            save_library(&state);
            Ok(request.respond(json_response(200, &library_json(&state)))?)
        }
        (Method::Post, "/api/history/remove") => {
            let Some(body) = parse_json_body(&mut request) else {
                return Ok(request.respond(json_response(400, &json!({"error":"invalid json"})))?);
            };
            let id = body_str(&body, "id");
            let source_key = body_str(&body, "source_key");
            {
                let mut d = lock_data(&state);
                d.history
                    .retain(|h| !(h.id == id && h.source_key == source_key));
            }
            save_library(&state);
            Ok(request.respond(json_response(200, &library_json(&state)))?)
        }
        (Method::Post, "/api/history/clear") => {
            {
                let mut d = lock_data(&state);
                d.history.clear();
            }
            save_library(&state);
            Ok(request.respond(json_response(200, &library_json(&state)))?)
        }
        (Method::Get, "/img") => serve_remote(&state, request, &params, false),
        (Method::Get, "/proxy") => serve_remote(&state, request, &params, true),
        (Method::Get, "/hls") => serve_hls(&state, request, &params),
        _ => Ok(request.respond(json_response(404, &json!({"error":"not found"})))?),
    }
}

fn categories_json(cats: &[Category]) -> Value {
    Value::Array(
        cats.iter()
            .map(|c| {
                json!({
                    "id": c.id,
                    "name": c.name,
                    "filters": c.filters.iter().map(|f| json!({
                        "key": f.key,
                        "name": f.name,
                        "values": f.values.iter().map(|(v, n)| json!({"v": v, "n": n})).collect::<Vec<_>>(),
                    })).collect::<Vec<_>>(),
                })
            })
            .collect(),
    )
}

fn decode_headers(state: &WebState, params: &HashMap<String, String>) -> Headers {
    let mut headers: Headers = params
        .get("h")
        .and_then(|h| URL_SAFE_NO_PAD.decode(h).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    if let Some(site_key) = params.get("site") {
        if let Some((site, _)) = site_and_cfg(state, site_key) {
            for (k, v) in site.header {
                headers.entry(k).or_insert(v);
            }
        }
    }
    if !headers.keys().any(|k| k.eq_ignore_ascii_case("user-agent")) {
        headers.insert("User-Agent".to_string(), DEFAULT_UA.to_string());
    }
    headers
}

fn proxy_url(state: &WebState, endpoint: &str, url: &str, h: &str) -> String {
    let mut out = format!("{}?u={}&h={}", endpoint, urlencoding::encode(url), urlencoding::encode(h));
    if !state.token.is_empty() {
        out.push_str("&token=");
        out.push_str(&urlencoding::encode(&state.token));
    }
    out
}

fn serve_remote(
    state: &WebState,
    request: Request,
    params: &HashMap<String, String>,
    stream: bool,
) -> anyhow::Result<()> {
    let target = params.get("u").cloned().unwrap_or_default();
    if target.is_empty() {
        return Ok(request.respond(json_response(400, &json!({"error":"u required"})))?);
    }
    let headers = decode_headers(state, params);
    let mut req = state.blocking.get(&target);
    for (k, v) in &headers {
        if k.eq_ignore_ascii_case("host") || k.eq_ignore_ascii_case("accept-encoding") {
            continue;
        }
        req = req.header(k, v);
    }
    if let Some(range) = request
        .headers()
        .iter()
        .find(|h| h.field.equiv("Range"))
        .map(|h| h.value.as_str().to_string())
    {
        req = req.header("Range", range);
    }
    let resp = match req.send() {
        Ok(r) => r,
        Err(e) => {
            return Ok(request.respond(json_response(
                502,
                &json!({"error":format!("{e:#}")}),
            ))?)
        }
    };
    let status = resp.status().as_u16();
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let content_length = resp
        .headers()
        .get(reqwest::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok());
    let content_range = resp
        .headers()
        .get(reqwest::header::CONTENT_RANGE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_string());

    if !stream {
        // Images are small enough to buffer, which lets us set a cache header.
        let mut bytes = Vec::new();
        let mut resp = resp;
        resp.read_to_end(&mut bytes)?;
        let mut response = Response::from_data(bytes)
            .with_status_code(StatusCode(status))
            .with_header(header("Content-Type", &content_type))
            .with_header(header("Cache-Control", "public, max-age=86400"));
        if let Some(cr) = content_range {
            response.add_header(header("Content-Range", &cr));
        }
        return Ok(request.respond(response)?);
    }

    let mut response = Response::new(
        StatusCode(status),
        vec![
            header("Content-Type", &content_type),
            header("Accept-Ranges", "bytes"),
            header("Cache-Control", "no-store"),
        ],
        resp,
        content_length,
        None,
    );
    if let Some(cr) = content_range {
        response.add_header(header("Content-Range", &cr));
    }
    Ok(request.respond(response)?)
}

fn serve_hls(
    state: &WebState,
    request: Request,
    params: &HashMap<String, String>,
) -> anyhow::Result<()> {
    let target = params.get("u").cloned().unwrap_or_default();
    if target.is_empty() {
        return Ok(request.respond(json_response(400, &json!({"error":"u required"})))?);
    }
    let headers = decode_headers(state, params);
    let mut req = state.blocking.get(&target);
    for (k, v) in &headers {
        if k.eq_ignore_ascii_case("host") || k.eq_ignore_ascii_case("accept-encoding") {
            continue;
        }
        req = req.header(k, v);
    }
    let resp = match req.send() {
        Ok(r) => r,
        Err(e) => {
            return Ok(request.respond(json_response(
                502,
                &json!({"error":format!("{e:#}")}),
            ))?)
        }
    };
    let final_url = resp.url().to_string();
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let mut text = String::new();
    let mut resp = resp;
    resp.read_to_string(&mut text)?;
    let is_m3u8 = final_url.to_ascii_lowercase().contains("m3u8")
        || content_type.to_ascii_lowercase().contains("mpegurl")
        || text.trim_start().starts_with("#EXTM3U");
    if !is_m3u8 {
        let mut response = Response::from_string(text)
            .with_status_code(StatusCode(200))
            .with_header(header("Content-Type", if content_type.is_empty() { "application/octet-stream" } else { &content_type }));
        response.add_header(header("Cache-Control", "no-store"));
        return Ok(request.respond(response)?);
    }
    let h = params.get("h").cloned().unwrap_or_default();
    let rewritten = rewrite_hls(&text, &final_url, &h, state);
    Ok(request.respond(
        Response::from_string(rewritten)
            .with_status_code(StatusCode(200))
            .with_header(header("Content-Type", "application/vnd.apple.mpegurl"))
            .with_header(header("Cache-Control", "no-store")),
    )?)
}

fn rewrite_hls(text: &str, base: &str, h: &str, state: &WebState) -> String {
    let uri_re = Regex::new(r#"URI="([^"]*)""#).expect("uri regex");
    let mut out = String::with_capacity(text.len() + 256);
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            out.push('\n');
            continue;
        }
        if trimmed.starts_with('#') {
            let replaced = uri_re.replace_all(trimmed, |caps: &regex::Captures| {
                let uri = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                if uri.is_empty() || uri.starts_with("data:") {
                    return caps.get(0).unwrap().as_str().to_string();
                }
                let abs = resolve_url(base, uri);
                let endpoint = if abs.to_ascii_lowercase().contains("m3u8") {
                    "/hls"
                } else {
                    "/proxy"
                };
                format!(r#"URI="{}""#, proxy_url(state, endpoint, &abs, h))
            });
            out.push_str(&replaced);
            out.push('\n');
            continue;
        }
        let abs = resolve_url(base, trimmed);
        let endpoint = if abs.to_ascii_lowercase().contains("m3u8")
            || is_media_url(&abs) && abs.to_ascii_lowercase().contains(".m3u8")
        {
            "/hls"
        } else {
            "/proxy"
        };
        out.push_str(&proxy_url(state, endpoint, &abs, h));
        out.push('\n');
    }
    out
}
