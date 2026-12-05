#!/bin/bash
set -e
cd /opt/qy-movie
git pull --ff-only
cd web
printf 'QY_TOKEN=\n' > .env
docker compose up -d --build
docker compose ps
