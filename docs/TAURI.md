# Tauri 桌面外壳（PoC）

这是把桌面端迁移到 Tauri 2 的第一版可运行原型。目标不是重写功能，而是**复用网页版界面**。

## 当前状态

已跑通：

- Tauri 窗口启动时自动启动内嵌 `qy-movie-server`（仅监听 `127.0.0.1`，随机端口 + 随机 token）
- WebView2 加载 `http://127.0.0.1:<port>/?token=...`
- 无边框窗口 + 自定义标题栏
- 自绘最小化 / 最大化·还原 / 关闭按钮
- 标题栏拖动、边缘缩放
- 关闭确认（退出 / 取消）
- 网页版的源管理、搜索、详情、播放、直播全部沿用
- 窗口图标使用黑猫抱鱼

## 构建与运行

```powershell
cargo build --release --manifest-path src-tauri/Cargo.toml

# 产物
target\release\qy-movie-tauri.exe
target\release\WebView2Loader.dll
```

两个文件必须放在同一目录。也可以使用根目录的 `build-tauri.ps1`。

```powershell
.\qy-movie-tauri.exe
```

要求：Windows 10/11 已安装 **WebView2 Runtime**（Win11 通常自带）。

数据目录：

```
%LOCALAPPDATA%\QYMovie\tauri\sources.json
```

与网页版 (`web-data`) 的数据互相独立。

## 代码复用

| 复用 | 说明 |
| --- | --- |
| `src/lib.rs` + `model/config/net/source/live/util` | 100% |
| `src/server.rs` | 100%（内嵌启动） |
| `web/index.html / style.css / app.js` | 100% |
| `src-tauri/src/main.rs` | 约 80 行外壳 |
| 原 `app.rs` / `ui/` / `images.rs` / `webplayer.rs` | 不再需要 |

egui 桌面代码已经删除，root crate 只保留核心与 Web 服务端；后续可以把
`qy-core` 抽成独立 crate，进一步缩小体积与编译时间。

## 与早期 egui 版的差距

Tauri PoC 目前依赖网页版 API，所以还缺：

- 收藏
- 历史 / 断点续播
- mpv 播放（可选）
- 本地文件、字幕等桌面能力
- 系统托盘 / 开机自启 / 安装包

## 构建安装包

当前 `tauri.conf.json` 里 `bundle.active = false`，只生成 exe。要生成 NSIS/MSI 安装包需要
安装 Tauri CLI 后运行：

```powershell
cargo install tauri-cli --version "^2"
cargo tauri build --manifest-path src-tauri/Cargo.toml
```

安装包会自动处理 WebView2 引导（按配置）。

## 限制

- 网页版和 Tauri 版都只支持 `type 0/1/4` 的 CMS 源，不支持 Spider/JAR 源。
- 不能调用 mpv 时，播放完全依赖 WebView2 + hls.js。
- 内嵌 HTTP 服务端口仅本机可访问。

## 下一步建议

1. 把 Tauri 版补到与旧桌面版功能对齐（收藏、历史、mpv）。
2. 抽出 `qy-core`，减少桌面/Web 依赖耦合。
3. 用 Tauri CLI 生成正式安装包。
4. 后续只维护一份 Web UI 和一份 Rust 核心。
