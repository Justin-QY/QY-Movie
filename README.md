# QY MOVIE · Tauri 桌面版 + Web 版

用 **Rust** 重写的 QY-Movie（TVBox / AVBox 影视聚合播放器）。

桌面端使用 **Tauri 2 + WebView2**，网页端使用同一套 Web UI 和 Rust 服务端。
没有 egui 代码，桌面端和网页端共用一份界面。

> **免责声明**：本项目是开源的播放器框架，仅提供界面、源配置管理和播放能力。
> **不预置、不内置、不提供任何影视内容、直播频道、节目单、订阅服务或解析接口。**
> 所有内容均来自用户自行导入的第三方配置。请遵守所在地区法律法规，仅访问合法内容。

参考项目：[Justin-QY/QY-Movie](https://github.com/Justin-QY/QY-Movie)（AGPL-3.0）。

---

## 截图

| Tauri 桌面版 | 关闭确认 |
| --- | --- |
| ![桌面版](docs/screenshots/desktop-home.png) | ![关闭确认](docs/screenshots/desktop-close.png) |

| Web 首页 | Web 搜索 |
| --- | --- |
| ![Web 首页](docs/screenshots/web-home.jpg) | ![Web 搜索](docs/screenshots/web-search.jpg) |

| Web 详情 | Web 源管理（换源） |
| --- | --- |
| ![Web 详情](docs/screenshots/web-detail.jpg) | ![Web 源管理](docs/screenshots/web-sources.jpg) |

## 功能

- **Tauri 2 桌面端**
  - 无边框窗口、自定义最小化 / 最大化 / 关闭
  - 关闭确认（退出 / 取消）
  - 标题栏拖动、窗口边缘缩放
  - 内嵌 Rust 服务端，WebView2 加载本地页面
  - 数据目录：`%LOCALAPPDATA%\QYMovie\tauri`
- **Web 版**
  - 浏览器直接访问，可部署到域名
  - 内嵌 Rust HTTP 服务端，`/proxy` 透传 Range/Referer/UA
  - `/hls` 改写 m3u8（主列表、子列表、key、分片）
  - 内嵌 hls.js，不依赖 CDN
- **源管理**
  - 新增、切换、刷新、删除 TVBox / AVBox 配置
  - 支持接口仓库（`urls[]`）自动展开
  - 配置持久化在服务端
- **站点**
  - XML CMS（type 0）、JSON CMS（type 1）、扩展 JSON（type 4）
  - 分类、筛选、分页、首页推荐
  - 多站点并发搜索
  - 详情、多线路、剧集
- **直播**
  - M3U / M3U8 / TVBox TXT
  - 分组、频道筛选
- **界面**
  - 白色毛玻璃 + 蓝色主色
  - 深色主题
  - 响应式布局

## 不支持

- **Spider / JAR / JS / Python 源（type 3）**
- `;pk;` 加密配置
- 收藏、历史、断点续播（Web/Tauri 版尚未实现）
- mpv 播放（当前使用 WebView2 + hls.js）
- 字幕外挂、弹幕、TMDB、DLNA

> 很多 2026 年的热门配置（包括“饭太硬”）是 `type: 3` Spider 源，甚至 `spider.jar`
> 实际是含 `classes.dex` 的 Android APK。Rust 端无法加载，必须 Android 运行时。
> 具体实测见 [`docs/SOURCES_TEST.md`](docs/SOURCES_TEST.md)。

## 构建

### 一键打包

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

会生成：

```
qy-movie-tauri.exe      # Tauri 桌面端
WebView2Loader.dll      # 与桌面 exe 同目录
qy-movie-server.exe     # 独立 Web 服务端
dist\qy-movie-0.1.0-win64.zip
```

### 手动构建

```powershell
# 桌面端
cargo build --release --manifest-path src-tauri/Cargo.toml
# 产物：
# target\release\qy-movie-tauri.exe
# target\release\WebView2Loader.dll

# Web 服务端
cargo build --release --bin qy-movie-server
# 产物：target\release\qy-movie-server.exe
```

要求：

- Windows 10/11 x64
- Rust 1.80+
- WebView2 Runtime（Win11 通常自带）
- Node.js 只在运行开发模拟源时需要

## 运行

### 桌面端

```powershell
.\qy-movie-tauri.exe
```

`WebView2Loader.dll` 必须与 exe 在同一目录。  
首次打开进入「源管理」添加配置。

### Web 服务端

```powershell
.\qy-movie-server.exe --port 8090 --token "你的访问令牌" --data-dir web-data
```

浏览器打开：

```
http://127.0.0.1:8090/?token=你的访问令牌
```

域名 / HTTPS 部署：

- Caddy / Nginx 反向代理
- 或 Cloudflare Tunnel（无需公网 IP）

详见 [`docs/WEB_DEPLOY.md`](docs/WEB_DEPLOY.md)。

### 已配置的 Cloudflare Tunnel（本机）

隧道 `qy-movie` → `movie.qyder.com` → `http://127.0.0.1:8090`。

```powershell
powershell -ExecutionPolicy Bypass -File .\start-tunnel.ps1
```

`start-tunnel.ps1` 会自动拉起 Web 服务端和 cloudflared；`run-tunnel.vbs` 已放入
当前用户的「启动」文件夹，登录 Windows 后自动运行。

> 本机 DNS 会拒绝 SRV 查询，因此启动参数固定为
> `--region us --edge-ip-version 4`，否则 cloudflared 无法连接边缘节点。

## 配置格式

支持标准 TVBox JSON，例如：

```json
{
  "sites": [
    {
      "key": "demo",
      "name": "示例站点",
      "type": 1,
      "api": "https://example.com/api.php/provide/vod/",
      "searchable": 1,
      "filterable": 1
    }
  ],
  "parses": [
    {
      "name": "示例解析",
      "type": 1,
      "url": "https://jx.example.com/?url=",
      "ext": { "flag": ["qq", "youku"] }
    }
  ],
  "lives": [
    { "name": "示例直播", "url": "https://example.com/live.m3u" }
  ]
}
```

站点类型：

| type | 说明 | 支持 |
| --- | --- | --- |
| 0 | XML CMS | ✅ |
| 1 | JSON CMS | ✅ |
| 4 | 扩展 JSON CMS | ✅ |
| 3 | Spider / JAR / JS / Python | ❌ |

## 项目结构

```
src/
  lib.rs        公共核心
  model.rs      数据模型
  config.rs     TVBox 配置解析
  net.rs        HTTP 客户端（UTF-8/GBK、代理）
  source.rs     XML / JSON CMS 协议
  live.rs       M3U / TXT 直播
  server.rs     Web API、源管理、/proxy、/hls
  util.rs       工具函数
  bin/qy-movie-server.rs  Web 入口
src-tauri/
  src/main.rs   启动内嵌 server + WebView2 窗口
  tauri.conf.json
  capabilities/default.json
web/
  index.html    桌面/网页共用界面
  style.css     白色毛玻璃
  app.js        SPA、源管理、播放、Tauri 窗口控制
  hls.min.js    内置 HLS
assets/         图标、字体生成
docs/
  ARCHITECTURE.md
  WEB_DEPLOY.md
  TAURI.md
  SOURCES_TEST.md
  screenshots/
tools/
  mock-server.mjs  开发用合成数据源
```

## 开发模拟源

```powershell
node tools\mock-server.mjs 8765
```

然后在源管理添加 `http://127.0.0.1:8765/config.json`。

## 许可证

[AGPL-3.0](LICENSE)。

- 参考 [QY-Movie](https://github.com/Justin-QY/QY-Movie) 与
  [TVBoxOS](https://github.com/q215613905/TVBoxOS) 的接口协议。
- 内置 [hls.js](https://github.com/video-dev/hls.js)（Apache-2.0），许可证见
  `web/HLS-LICENSE.txt`。
