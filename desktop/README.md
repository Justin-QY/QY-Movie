# QY Movie 桌面版

Windows 桌面客户端：Rust + Tauri 2 + WebView2，无边框窗口，内置 Rust 服务端与网页 UI。
**完全独立**，不依赖 `web/` 或 `android/`。

## 构建

```powershell
cargo build --release --manifest-path desktop\src-tauri\Cargo.toml
```

产物：

```
desktop\target\release\qy-movie-tauri.exe
desktop\target\release\WebView2Loader.dll
```

要求 Windows 10/11 x64、Rust 1.80+、WebView2 Runtime（Win11 通常自带）。

## 运行

```powershell
.\qy-movie-tauri.exe
```

`WebView2Loader.dll` 必须与 exe 同目录。

- 无边框窗口，自定义最小化 / 最大化 / 关闭
- 关闭前确认（退出 / 取消）
- 标题栏拖动、窗口边缘缩放
- 收藏、观看历史、断点续播
- 数据目录：`%LOCALAPPDATA%\QYMovie\tauri`（`sources.json` 片源、`library.json` 收藏与历史）
- 窗口标题 **QY Movie 桌面版**，页脚显示 **QY for Windows · v0.1.0**

## 目录

```
src/            Rust 核心 + Web 服务端（独立完整副本）
ui/             内嵌网页
src-tauri/      Tauri 窗口外壳（Cargo.toml / tauri.conf.json / capabilities）
assets/         图标
```

更多说明见 [`../docs/DESKTOP.md`](../docs/DESKTOP.md)。

## 参考

工程结构参考 [Justin-QY/QY-MUSIC](https://github.com/Justin-QY/QY-MUSIC) 的多端组织方式。
支持 `type 0/1/4` CMS 配置；`type 3` Spider 源不支持。
