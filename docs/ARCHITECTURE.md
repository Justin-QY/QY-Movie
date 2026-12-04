# 架构说明

QY MOVIE 现在只有两条运行形态，**共用同一份 Rust 核心和 Web UI**：

```
┌──────────────────────────────┐
│ Tauri 2 桌面窗口 (WebView2)   │
│  └─ http://127.0.0.1:<port>  │
└──────────────┬───────────────┘
               │ 内嵌
┌──────────────▼───────────────┐
│ qy-movie-server (tiny_http)  │
│  /api/*  /proxy  /hls        │
└──────────────┬───────────────┘
               │
┌──────────────▼───────────────┐
│ qy-core                      │
│  config / source / live      │
│  net / model / util          │
└──────────────────────────────┘

浏览器 ── HTTP/HTTPS ──> qy-movie-server（同一套 Web UI）
```

## 模块

| 模块 | 职责 |
| --- | --- |
| `model.rs` | 站点、影片、剧集、解析器、直播、历史等类型 |
| `config.rs` | TVBox JSON 配置、接口仓库、本地文件 |
| `net.rs` | reqwest 客户端、UA、UTF-8/GBK、URL 拼接 |
| `source.rs` | XML / JSON CMS（type 0/1/4）、搜索、详情、播放解析 |
| `live.rs` | M3U / TXT 直播源 |
| `server.rs` | Web API、源管理、图片/视频代理、HLS 改写 |
| `util.rs` | MD5、时间格式、URL、媒体判断 |
| `web/` | 单页应用，Tauri 与浏览器共用 |
| `src-tauri/` | 启动内嵌 server，创建无边框窗口 |

## 请求链路

1. 页面调用 `/api/state`、`/api/home`、`/api/list`、`/api/search`、`/api/detail`。
2. 服务端从当前活动配置里取 `Site`，交给 `SourceClient`。
3. 播放前调用 `/api/resolve`：
   - 直链 → `/proxy` 或 `/hls`
   - 网页解析 → 返回 `is_page`，前端新标签打开
4. `/proxy`：
   - 透传 Referer / UA / Cookie 等请求头
   - 透传 Range、206、Content-Range
5. `/hls`：
   - 改写主列表/子列表/`URI="..."`/分片地址
   - 分片继续走 `/proxy`
6. 图片走 `/img`，服务端补站点 Referer。

## Tauri 启动

`src-tauri/src/main.rs`：

1. 选择空闲端口，生成随机 token；
2. 在后台线程启动 `qy_movie::server::run_with`；
3. 等待端口可连接；
4. 用 `WebviewWindowBuilder` 创建无边框窗口，加载
   `http://127.0.0.1:<port>/?token=...`；
5. 网页检测 `window.__TAURI__`，显示自定义标题栏与窗口按钮；
6. 关闭时 `onCloseRequested` 阻止默认关闭，弹出自定义确认框。

内嵌服务只监听 `127.0.0.1`，数据目录：

```
%LOCALAPPDATA%\QYMovie\tauri\sources.json
```

## Web 部署

`qy-movie-server` 绑定 `0.0.0.0:8090`（可配置），由 Caddy/Nginx/Cloudflare Tunnel
暴露 HTTPS 域名。源配置保存在 `web-data/sources.json`。

## 兼容性

- 支持 `type 0 / 1 / 4`。
- `type 3` 的 Spider/JAR/JS/Python 源不支持；很多热门配置的 `spider.jar` 实际是
  Android APK（classes.dex），需要 Android 运行时。
- 不做任何内容内置、抓取或再分发。
