#!/bin/bash
set -e
# Bring QY for WEB back online.
conf=/www/server/panel/vhost/nginx/movie.qyder.com.conf
if [ -f "$conf.app" ]; then
  cp "$conf" "$conf.maintenance" 2>/dev/null || true
  mv -f "$conf.app" "$conf"
fi

cd /opt/qy-movie/web
docker compose up -d
nginx -t && nginx -s reload

echo "QY for WEB is online: https://movie.qyder.com/"
