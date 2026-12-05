#!/bin/bash
set -e
# Take QY for WEB offline (keeps data and certs).
cd /opt/qy-movie/web
docker compose stop qy-web || true

conf=/www/server/panel/vhost/nginx/movie.qyder.com.conf
if [ -f "$conf" ]; then
  mv "$conf" "$conf.app"
fi
cp /opt/qy-movie/web/deploy/movie.qyder.com.maintenance.conf "$conf"
nginx -t && nginx -s reload

echo "QY for WEB is offline (503 maintenance page)."
