# 架构说明

仓库包含 **三个相互独立** 的版本，各自有完整源码，可单独构建发布，彼此没有编译依赖。

```
android/    QY for Android     Kotlin + Gradle
desktop/    QY Movie 桌面版     Rust + Tauri 2 + WebView2
web/        QY for WEB         Rust 单文件服务端 + 内嵌网页
```

`desktop/` 与 `web/` 各自携带一份相同的 Rust 核心与网页 UI（有意复制，便于独立演进）。

## QY for WEB

```
浏览器（手机 / 平板 / 电脑）
        │ HTTP/HTTPS
        ▼
qy-movie-server.exe（tiny_http，单进程）
  ├─ /             内嵌 index.html / style.css / app.js / hls.min.js
  ├─ /api/*        state / home / list / search / detail / resolve / live
  ├─ /img          图片代理（补 Referer，缓存）
  ├─ /proxy        视频代理（透传 Range / Referer / UA / Cookie）
  └─ /hls          m3u8 改写（主列表、子列表、key、分片）
        │
        ▼
TVBox / AVBox 第三方配置（type 0 / 1 / 4）
```

- 默认监听 `0.0.0.0:8090`，启动时打印本机与局域网地址。
- 前端为原生 HTML/CSS/JS 单页应用，内嵌 hls.js，不依赖 CDN。
- 数据目录默认 `web-data/`（源列表、当前源）。
- 服务器部署见 [`WEB_DEPLOY.md`](WEB_DEPLOY.md)。

### 请求链路

1. 页面调用 `/api/state`、`/api/home`、`/api/list`、`/api/search`、`/api/detail`。
2. 服务端从当前活动配置取 `Site`，交给 `SourceClient`。
3. 播放前调用 `/api/resolve`：
   - 直链 → `/proxy` 或 `/hls`
   - `/share/<hash>` 播放页 → 服务端抽取页面内嵌 m3u8
   - 网页解析 → 返回 `is_page`，前端新标签打开
4. `/proxy` 透传 Range、206、Content-Range。
5. `/hls` 改写主列表/子列表/`URI="..."`/分片地址。
6. 图片走 `/img`，服务端补站点 Referer。
7. 首页 / 列表 / 搜索结果缺封面时，服务端用一次 `ac=detail&ids=...` 批量补齐。

## QY Movie 桌面版

```
Tauri 2 窗口（WebView2）
        │ 加载 http://127.0.0.1:<随机端口>/?token=...
        ▼
内嵌 qy-movie-server（同一套 Rust 核心 + Web UI）
        │
        ▼
第三方配置
```

- 启动时选择空闲端口、生成随机 token，后台线程启动服务端，只监听 `127.0.0.1`。
- 数据目录：`%LOCALAPPDATA%\QYMovie\tauri`。
- 网页检测 `window.__TAURI__`，显示自定义标题栏、窗口按钮、关闭确认。
- 页脚按运行环境显示 **QY for Windows** 或 **QY for WEB**（含版本号）。
- 详见 [`DESKTOP.md`](DESKTOP.md)。

## QY for Android

`android/` 为原生 Kotlin 工程（Gradle），与原 QY-Movie 保持一致，不依赖 Rust 端。

## 模块（Rust，两套独立副本）

| 模块 | 职责 |
| --- | --- |
| `model.rs` | 站点、影片、剧集、解析器、直播等类型 |
| `config.rs` | TVBox JSON 配置、接口仓库、本地文件 |
| `net.rs` | reqwest 客户端、UA、UTF-8/GBK、URL 拼接 |
| `source.rs` | XML / JSON CMS（type 0/1/4）、搜索、详情、播放解析、播放页抽取、封面补齐 |
| `live.rs` | M3U / TXT 直播源 |
| `server.rs` | Web API、源管理、图片/视频代理、HLS 改写 |
| `util.rs` | MD5、时间格式、URL、媒体判断 |

## 兼容性

- 支持 `type 0 / 1 / 4`。
- `type 3` 的 Spider/JAR/JS/Python 源不支持；很多热门配置的 `spider.jar` 实际是
  Android APK（classes.dex），需要 Android 运行时。
- 不做任何内容内置、抓取或再分发。
