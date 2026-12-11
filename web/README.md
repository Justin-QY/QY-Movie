# QY for WEB

独立运行的网页版：一个 `qy-movie-server` 可执行文件，内置 Rust 服务端、网页 UI、
HLS 播放器和图片/视频代理。**不需要 Node、Nginx、数据库。**

## 构建

```powershell
cargo build --release --manifest-path web\Cargo.toml
```

产物：`web\target\release\qy-movie-server.exe`

## 运行

```powershell
# 局域网共享：手机/平板/其他电脑用浏览器打开
.\qy-movie-server.exe --host 0.0.0.0 --port 8090 --token 你的令牌

# 启动后自动打开本机浏览器
$env:QY_OPEN=1; .\qy-movie-server.exe --port 8090 --token 你的令牌

# 只允许本机
.\qy-movie-server.exe --host 127.0.0.1 --port 8090
```

启动后会打印本机和局域网地址：

```text
QY for WEB 2.0.0 is running
  Local:   http://127.0.0.1:8090/?token=你的令牌
  LAN:     http://192.168.x.x:8090/?token=你的令牌
```

手机与电脑连同一个 Wi-Fi，直接打开 `LAN` 地址即可，无需安装任何 App。

参数：

| 参数 | 说明 |
| --- | --- |
| `--host` | 监听地址，默认 `0.0.0.0`（局域网可访问） |
| `--port` | 端口，默认 `8090` |
| `--token` | 访问令牌，强烈建议在公网使用 |
| `--data-dir` | 数据目录，默认 `web-data` |

也支持环境变量 `QY_HOST` / `QY_PORT` / `QY_TOKEN` / `QY_DATA_DIR`。

## 数据目录

| 文件 | 内容 |
| --- | --- |
| `sources.json` | 片源列表与当前源 |
| `library.json` | 收藏与观看历史（含播放进度） |

收藏、历史、断点续播都保存在服务端数据目录，换浏览器或换设备打开同一个服务都能看到。

## 公网访问

- Caddy / Nginx 反向代理到 `127.0.0.1:8090`
- Docker 一键部署、systemd 守护进程：见 [`../docs/WEB_DEPLOY.md`](../docs/WEB_DEPLOY.md)

## 目录

```
src/       Rust 核心 + Web 服务端（独立完整副本）
ui/        内嵌网页（index.html / style.css / app.js / hls.min.js / icon.png）
deploy/    Nginx / Caddy / systemd 配置与上下线脚本
Dockerfile, docker-compose.yml, .env.example
```

支持 `type 0/1/4` CMS 配置；`type 3` Spider 源不支持。
