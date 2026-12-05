# QY Movie 桌面版（Tauri）

`desktop/` 是独立的 Windows 桌面版：Rust + Tauri 2 + WebView2，内置一份完整的
Rust 服务端和网页 UI，不依赖 `web/` 目录。

## 功能

- 启动时自动启动内嵌服务端（仅监听 `127.0.0.1`，随机端口 + 随机 token）
- WebView2 加载 `http://127.0.0.1:<port>/?token=...`
- 无边框窗口 + 自定义标题栏（最小化 / 最大化 / 关闭）
- 标题栏拖动、边缘缩放
- 关闭确认（退出 / 取消）
- 源管理、搜索、详情、播放、直播全部可用
- 收藏、观看历史、断点续播（进度保存在服务端数据目录）
- 窗口标题 **QY Movie 桌面版**，页脚显示 **QY for Windows · v0.1.0**

## 构建与运行

```powershell
cargo build --release --manifest-path desktop\src-tauri\Cargo.toml

# 产物
desktop\target\release\qy-movie-tauri.exe
desktop\target\release\WebView2Loader.dll
```

两个文件必须放在同一目录。也可以使用根目录的 `build.ps1`。

```powershell
.\qy-movie-tauri.exe
```

要求：Windows 10/11 已安装 **WebView2 Runtime**（Win11 通常自带）。

数据目录：

```
%LOCALAPPDATA%\QYMovie\tauri\sources.json    片源列表与当前源
%LOCALAPPDATA%\QYMovie\tauri\library.json    收藏与观看历史（含播放进度）
```

与网页版 (`web-data`) 的数据互相独立。

## 目录

| 路径 | 说明 |
| --- | --- |
| `desktop/src/` | Rust 核心 + Web 服务端（独立副本） |
| `desktop/ui/` | 内嵌网页（index.html / style.css / app.js / hls.min.js） |
| `desktop/src-tauri/src/main.rs` | 窗口外壳 |
| `desktop/src-tauri/tauri.conf.json` | Tauri 配置（`frontendDist: ../ui`） |
| `desktop/src-tauri/capabilities/default.json` | 窗口权限 + 本地来源白名单 |
| `desktop/assets/` | 图标 |

## 窗口 API 权限

窗口加载的是 `http://127.0.0.1:<port>`，对 Tauri 属于远程来源，
必须显式放行才能调用窗口 API（最小化、最大化、关闭）：

```json
"remote": { "urls": ["http://127.0.0.1:*"] }
```

## 与完整桌面版的差距

- 收藏、历史 / 断点续播
- mpv 播放（可选）
- 本地文件、字幕等桌面能力
- 系统托盘 / 开机自启 / 安装包

## 构建安装包

当前 `tauri.conf.json` 里 `bundle.active = false`，只生成 exe。生成 NSIS/MSI 需要 Tauri CLI：

```powershell
cargo install tauri-cli --version "^2"
cargo tauri build --manifest-path desktop\src-tauri\Cargo.toml
```

## 限制

- 只支持 `type 0/1/4` 的 CMS 源，不支持 Spider/JAR 源。
- 播放依赖 WebView2 + hls.js。
- 内嵌 HTTP 服务端口仅本机可访问。
