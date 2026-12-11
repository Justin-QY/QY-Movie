# QY MOVIE

基于 TVBox / AVBox 配置的影视聚合播放器。仓库里有 **三个互相独立** 的版本，各自完整源码，可单独构建、单独发布。

| 版本 | 目录 | 技术栈 | 设备 |
| --- | --- | --- | --- |
| QY for Android | [`android/`](android/) | Kotlin / Gradle | 手机、电视盒子 |
| QY Movie 桌面版 | [`desktop/`](desktop/) | Rust + Tauri 2 + WebView2 | Windows 10/11 |
| QY for WEB | [`web/`](web/) | Rust 单文件服务端 + 内嵌网页 | 浏览器直接打开 |

不内置任何影视内容或解析接口，内容全部来自你自己导入的第三方配置。

## 2.0.0 更新

- 桌面版与网页版改用 Apple Style：克制的黑白灰底色、单一系统蓝强调色、细边框卡片与更轻的层级。
- 手机网页新增底部标签栏与“更多”面板，电脑版保留侧栏并重做首页 Hero、片单和筛选区。
- Android 新增 Apple 主题风格，统一首页推荐、设置卡片、底部导航、海报卡片与窗口背景；原有系统取色和自定义主题仍可切换。

## 构建

```powershell
# QY for WEB：单个 exe，启动后打印本机与局域网地址；需要鉴权时加 --token 令牌
cargo build --release --manifest-path web\Cargo.toml
.\web\target\release\qy-movie-server.exe --port 8090

# QY Movie 桌面版：exe 需与 WebView2Loader.dll 同目录
cargo build --release --manifest-path desktop\src-tauri\Cargo.toml

# 一键打包 Windows 产物（两个 exe + dist\qy-movie-2.0.0-win64.zip）
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

```bash
# QY for Android
cd android && ./gradlew assembleDebug
```

## 功能

- TVBox 配置 `type 0 / 1 / 4`（XML / JSON CMS）
- 分类、筛选、分页、首页推荐；多站点并发搜索，同名影片合并
- 详情、多线路、剧集；直链与 m3u8 播放（内置 `/hls`、`/proxy`、`/img`）
- 收藏、观看历史、断点续播（保存在服务端数据目录）
- 直播（M3U / M3U8 / TXT）、源管理、浅色 / 深色主题

## 不支持

- `type 3` Spider / JAR / JS / Python 源、`;pk;` 加密配置
- 跨设备账号同步、外挂字幕、弹幕、TMDB、DLNA

## 文档

| 文档 | 内容 |
| --- | --- |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | 架构与请求链路 |
| [`docs/DESKTOP.md`](docs/DESKTOP.md) | 桌面版说明与窗口权限 |
| [`docs/WEB_DEPLOY.md`](docs/WEB_DEPLOY.md) | 服务器部署（Docker / Nginx / Caddy / systemd） |
| [`docs/SOURCES_TEST.md`](docs/SOURCES_TEST.md) | 公开配置兼容性实测 |

## 目录

```
android/   QY for Android（Kotlin 原生工程）
desktop/   QY Movie 桌面版（src/ ui/ src-tauri/ assets/）
web/       QY for WEB（src/ ui/ deploy/）
docs/      文档
tools/     本地启动脚本、模拟源
build.ps1  一键打包
```

## 免责声明

仅用于播放器框架与协议兼容性学习，不提供、不托管、不分发任何影视内容；第三方配置的合法性与内容由提供方和使用者自行负责。

## 许可证

[AGPL-3.0](LICENSE)。Android 端源自 [Justin-QY/QY-Movie](https://github.com/Justin-QY/QY-Movie)，内置 [hls.js](https://github.com/video-dev/hls.js)（Apache-2.0）。
