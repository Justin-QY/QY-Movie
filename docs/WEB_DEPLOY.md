# 网页版部署指南

网页版是独立目录 `web/`：一个 `qy-movie-server` 可执行文件，自带 Rust 服务端与网页 UI。

- 独立构建、独立发布，不依赖桌面版；
- 前端是 `web/ui/` 下的原生 HTML/CSS/JS，通过浏览器访问；
- 支持在网页里**新增、切换、刷新、删除源**；
- 播放使用浏览器 `<video>` + hls.js，服务端提供 `/proxy` 和 `/hls` 代理（解决 Referer、UA、CORS、Range、HLS 改写）。
- 播放页内置本地 `hls.js`（`/hls.min.js`），不依赖外网 CDN。

> 免责声明同桌面版：不内置任何内容，仅提供播放器框架；请只导入你有权访问的源。

## 1. 构建

```powershell
cargo build --release --manifest-path web\Cargo.toml
# 产物
web\target\release\qy-movie-server.exe
```

也可以继续用 `build.ps1`，打包时会把 server 放进 `dist`（见文末）。

## 2. 本机运行

```powershell
.\qy-movie-server.exe --port 8090 --token "换成你的访问令牌" --data-dir web-data
```

浏览器打开：

```
http://127.0.0.1:8090/?token=换成你的访问令牌
```

令牌会保存到 localStorage，并从地址栏移除；之后直接访问 `http://127.0.0.1:8090/` 即可。
启动时控制台会直接打印本机和局域网地址，手机/平板/其他电脑连同一个 Wi-Fi，
打开 `LAN` 地址即可使用（需放行 Windows 防火墙端口）。

```powershell
# 管理员 PowerShell：放行 8090 入站（仅建议在可信局域网）
netsh advfirewall firewall add rule name="QY for WEB 8090" dir=in action=allow protocol=TCP localport=8090
```

- `--token` 为空时站点公开；**放到公网必须设置 token**。
- 首次进入「源管理」添加 TVBox 配置 URL，或直接粘贴 JSON；添加时可勾选「立即切换」。
- 源保存在 `web-data/sources.json`，可备份/迁移。

参数：

| 参数 | 环境变量 | 默认 |
| --- | --- | --- |
| `--host` | `QY_HOST` | `0.0.0.0` |
| `--port` | `QY_PORT` | `8090` |
| `--token` | `QY_TOKEN` | 空（公开） |
| `--data-dir` | `QY_DATA_DIR` | `web-data` |

## 3. 用域名访问

### 方案 A：Caddy 反向代理 + 自动 HTTPS（推荐）

安装 [Caddy](https://caddyserver.com/)，`Caddyfile`：

```caddyfile
movie.example.com {
    encode zstd gzip
    reverse_proxy 127.0.0.1:8090
}
```

把域名的 A/AAAA 记录指向服务器，Caddy 会自动申请 Let's Encrypt 证书。

### 方案 B：Cloudflare Tunnel（不开放端口）

适合家里 Windows 电脑 / 没有公网 IP：

```powershell
# 安装 cloudflared 后
cloudflared tunnel --url http://127.0.0.1:8090
```

或在 Cloudflare Zero Trust 里创建命名隧道，把 `movie.example.com` 指向
`http://127.0.0.1:8090`。这样浏览器通过 HTTPS 域名访问，本机不需要公网 IP。

### 方案 C：Nginx

```nginx
server {
    listen 443 ssl http2;
    server_name movie.example.com;

    ssl_certificate     /etc/letsencrypt/live/movie.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/movie.example.com/privkey.pem;

    location / {
        proxy_pass http://127.0.0.1:8090;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_buffering off;          # 视频流式播放
        proxy_read_timeout 3600s;
    }
}
```

### 方案 D：Docker（推荐，服务器部署）

仓库自带 `web/Dockerfile` 和 `web/docker-compose.yml`：

```bash
cd web
echo "QY_TOKEN=换成你的令牌" > .env
docker compose up -d --build
```

映射关系：`127.0.0.1:8090 -> 容器 8090`，数据持久化在 `web/data/`。
然后用 Caddy / Nginx 反代到 `127.0.0.1:8090`，或直接改 compose 的端口映射。

### 方案 E：Linux 服务器 + systemd

1. 从 GitHub Actions 的 `Build QY for WEB (Linux)` 下载
   `qy-movie-web-linux-x86_64.tar.gz`，解压到 `/opt/qy-web/`。
2. 安装服务：

```bash
sudo useradd -r -s /usr/sbin/nologin qyweb || true
sudo mkdir -p /opt/qy-web
sudo tar -xzf qy-movie-web-linux-x86_64.tar.gz -C /opt/qy-web
sudo chown -R qyweb:qyweb /opt/qy-web

sudo cp web/deploy/qy-web.service /etc/systemd/system/
sudo sed -i 's/change-me/你的令牌/' /etc/systemd/system/qy-web.service
sudo systemctl daemon-reload
sudo systemctl enable --now qy-web
```

3. 反代：把 `web/deploy/Caddyfile` 或 `web/deploy/nginx.conf` 里的
   `movie.example.com` 换成你的域名，DNS A 记录指向服务器 IP。

```bash
sudo caddy run --config /etc/caddy/Caddyfile
# 或
sudo cp web/deploy/nginx.conf /etc/nginx/sites-available/qy-web
sudo ln -s /etc/nginx/sites-available/qy-web /etc/nginx/sites-enabled/
sudo nginx -t && sudo systemctl reload nginx
```

之后其他人直接访问 `https://movie.example.com/?token=你的令牌` 即可，
首次打开后令牌会保存在浏览器里，后续只需访问域名。

## 4. 开机自启（Windows）

### NSSM

```powershell
nssm install QYMovieWeb "C:\path\qy-movie-server.exe"
nssm set QYMovieWeb AppParameters "--port 8090 --token 你的令牌 --data-dir C:\path\web-data"
nssm start QYMovieWeb
```

### 任务计划程序

- 触发器：登录时 / 开机时
- 操作：启动 `qy-movie-server.exe`
- 参数：`--port 8090 --token 你的令牌 --data-dir C:\path\web-data`

## 5. 访问与安全

- **必须设置 token**，并通过 HTTPS（Caddy/Cloudflare）访问。
- 令牌会出现在媒体 URL 的 `token=` 参数里；如果担心日志泄露，可在反代层再加一层
  Basic Auth 或 Cloudflare Access。
- 不建议把端口直接暴露到公网；优先 Cloudflare Tunnel 或 Nginx/Caddy 反代。
- 站点仅适合个人/家庭使用，请遵守当地法律与源站条款。

## 6. 网页功能

- 首页：站点切换、分类、筛选、推荐、海报网格、加载更多
- 搜索：跨站并发搜索、按站点分组、失败提示、同名影片聚合（标注可用源数量）
- 详情：线路、剧集、简介
- 播放：浏览器内 `<video>` + hls.js；解析页会在新标签打开
- 直播：M3U/TXT 源、分组、频道筛选
- 源管理：新增 / 切换 / 刷新 / 删除，**这是网页换源入口**
- 跟随桌面版的白色毛玻璃风格，响应式适配手机

## 7. 与桌面版的差异

- 网页版不能调用 mpv，播放完全依赖浏览器（HLS 需要 hls.js，Safari 原生支持较好）。
- 不支持 Spider/JAR/JS/Python 源（与桌面版一致）。
- 不支持本地文件、DLNA、字幕外挂等桌面能力。
- 服务端必须常驻运行；桌面版不需要。

## 8. 打包

`build.ps1` 会把 `qy-movie-server.exe` 一并复制到根目录并打进 zip。Web 前端
（`web/`）已经通过 `include_str!` 编译进 server，不需要单独部署静态文件。

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
dist\qy-movie-2.0.0-win64.zip
```

## 9. 线上部署记录

当前 QY for WEB 已部署在一台 Ubuntu 24.04 (arm64) 服务器：

| 项目 | 值 |
| --- | --- |
| 域名 | https://movie.qyder.com |
| 反向代理 | Nginx（/www/server/panel/vhost/nginx/movie.qyder.com.conf） |
| 证书 | Let's Encrypt（acme.sh，自动续期） |
| 应用 | Docker Compose（/opt/qy-movie/web） |
| 监听 | 127.0.0.1:8090（仅本机，公网走 Nginx 443） |
| 数据 | /opt/qy-movie/web/data |

访问 `https://movie.qyder.com/`（当前未启用令牌，公开访问）。如需限制访问，在 `/opt/qy-movie/web/.env` 设置 `QY_TOKEN=你的令牌` 后重启容器。

> 该服务器位于海外，部分国内 CDN（例如「优质资源」使用的 yzzy31）会按地区拒绝，
> 实测「猫眼资源」等可以正常播放；在站点下拉框里切换片源即可。
临时下线：`bash web/deploy/offline-web.sh`（停止容器并显示维护页，数据保留）
重新上线：`bash web/deploy/online-web.sh`
