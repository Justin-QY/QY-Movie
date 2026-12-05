# QY MOVIE · 三端独立源码

QY MOVIE 是基于 TVBox / AVBox 配置的影视聚合播放器。仓库包含 **三个相互独立** 的版本，
各自有完整源码，可单独构建、单独发布：

| 版本 | 目录 | 技术栈 | 适用设备 |
| --- | --- | --- | --- |
| **QY for Android** | [`android/`](android/) | Kotlin / Android | 安卓手机、电视盒子 |
| **QY for Windows** | [`desktop/`](desktop/) | Rust + Tauri 2 + WebView2 | Windows 10/11 桌面 |
| **QY for WEB** | [`web/`](web/) | Rust（单文件服务端 + 内嵌网页） | 手机、平板、电脑，浏览器直接打开 |

> **三个版本互不依赖**：`web/` 与 `desktop/` 各自带一份完整 Rust 核心和网页 UI，
> 可以分别修改、分别发布；`android/` 是原生 Kotlin 工程。
> 不预置、不内置、不提供任何影视内容或解析接口，内容全部来自用户自行导入的第三方配置。

## 在线访问

QY for WEB 已部署在服务器，直接打开即可：

```
https://movie.qyder.com
```

> 当前为公开访问（未启用令牌）。如需限制访问，在服务器 `web/.env` 设置
> `QY_TOKEN=你的令牌` 后重启容器即可。

部署方式见 [`docs/WEB_DEPLOY.md`](docs/WEB_DEPLOY.md)。

参考与致谢：

- [Justin-QY/QY-Movie](https://github.com/Justin-QY/QY-Movie)（Android，AGPL-3.0）
- [Justin-QY/QY-MUSIC](https://github.com/Justin-QY/QY-MUSIC)（三端工程结构参考）
- [Justin-QY/Playhub](https://github.com/Justin-QY/Playhub)（网页端聚合交互参考）

---

## QY for WEB（独立运行，其他设备用浏览器打开）

`web/` 只有一个可执行文件，前端、HLS 播放器、代理全部内嵌，**不需要 Node、Nginx 或数据库**。

```powershell
# 构建
cargo build --release --manifest-path web\Cargo.toml

# 运行：监听 0.0.0.0，局域网内手机/电脑都能打开
.\web\target\release\qy-movie-server.exe --port 8090 --token 你的令牌
```

启动后控制台会直接打印地址：

```text
QY for WEB 0.1.0 is running
  Local:   http://127.0.0.1:8090/?token=你的令牌
  LAN:     http://192.168.2.102:8090/?token=你的令牌
  手机 / 平板 / 其他电脑连同一个 Wi-Fi，用上面的 LAN 地址打开即可。
```

- 同一 Wi-Fi：手机/其他电脑打开 `LAN` 地址即可，无需安装 App。
- 公网：用 Caddy / Nginx 反代，或 Cloudflare Tunnel，见 [`docs/WEB_DEPLOY.md`](docs/WEB_DEPLOY.md)。
- 本仓库已配置 `movie.qyder.com`（Cloudflare Tunnel → 本机 8090），
  启动脚本为根目录 [`start-tunnel.ps1`](start-tunnel.ps1)。

数据目录默认 `web-data/`，保存源列表和当前源。

## QY for Windows（桌面客户端）

`desktop/` 是 Windows 原生窗口（Tauri 2 + WebView2），内置同一套 Rust 服务端与网页 UI，
不占用公网端口，数据保存在 `%LOCALAPPDATA%\QYMovie\tauri`。

```powershell
cargo build --release --manifest-path desktop\src-tauri\Cargo.toml
# 产物：desktop\target\release\qy-movie-tauri.exe + WebView2Loader.dll
```

运行 `qy-movie-tauri.exe` 即可；`WebView2Loader.dll` 必须与 exe 同目录。
无边框窗口、自定义最小化/最大化/关闭、关闭确认。

## QY for Android

`android/` 为原 QY-Movie 安卓工程（Kotlin，Gradle）。用 Android Studio 打开 `android/`
或执行：

```bash
cd android
./gradlew assembleDebug
```

---

## 一键打包（Windows）

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

生成：

```
qy-movie-tauri.exe      # QY for Windows
WebView2Loader.dll
qy-movie-server.exe     # QY for WEB
dist\qy-movie-0.1.0-win64.zip
```

## 支持能力

- TVBox 配置：`type 0`（XML CMS）、`type 1`（JSON CMS）、`type 4`（扩展 JSON）
- 分类、筛选、分页、首页推荐
- 多站点并发搜索
- 搜索结果聚合：同名影片自动合并，标注可用源数量
- 详情、多线路、剧集
- 直链 / m3u8 播放；`/hls` 改写主列表、子列表、key、分片
- `/proxy` / `/img` 透传 Referer、UA、Range
- 直播：M3U / M3U8 / TXT
- 源管理：新增、切换、刷新、删除、接口仓库展开
- 界面：白色毛玻璃 + 深色主题，桌面与网页共用一份 UI，按运行环境显示
  **QY for Windows** 或 **QY for WEB** 及版本号

## 不支持

- `type 3` Spider / JAR / JS / Python 源（含“饭太硬”等 2026 年热门配置）
- `;pk;` 加密配置
- 收藏、历史、断点续播（Web / Windows 版尚未实现）
- 外挂字幕、弹幕、TMDB、DLNA

> 实测记录见 [`docs/SOURCES_TEST.md`](docs/SOURCES_TEST.md)。

## 目录结构

```
android/            QY for Android（Kotlin 原生工程）
desktop/            QY for Windows
  src/              Rust 核心 + Web 服务端
  ui/               内嵌网页
  src-tauri/        Tauri 窗口外壳
  assets/           图标
web/                QY for WEB
  src/              Rust 核心 + Web 服务端（独立副本）
  ui/               内嵌网页
  assets/           图标
docs/               文档与截图
tools/              开发用模拟源
build.ps1           一键打包 Windows 产物
start-tunnel.ps1    Cloudflare Tunnel 启动脚本
```

## 免责声明

本项目仅用于播放器框架与协议兼容性学习，不提供、不托管、不分发任何影视内容。
第三方配置的合法性、稳定性与内容由提供方和使用者自行负责。

## 许可证

[AGPL-3.0](LICENSE)。内置 [hls.js](https://github.com/video-dev/hls.js)（Apache-2.0）。
