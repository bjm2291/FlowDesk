#!/usr/bin/env bash
set -e
data_dir="${1:-}"
if [[ -n "$data_dir" && "$data_dir" != /* ]]; then
  data_dir="$PWD/$data_dir"
fi
cd "$(dirname "$0")"
if [ ! -f "./pocketbase" ]; then
  echo "[提示] 未检测到 ./pocketbase 可执行文件"
  echo "请先从 https://github.com/pocketbase/pocketbase/releases 下载并解压到此目录。"
  exit 1
fi
chmod +x ./pocketbase
(sleep 1 && (open "http://127.0.0.1:8090" 2>/dev/null || xdg-open "http://127.0.0.1:8090" 2>/dev/null || true)) &
./pocketbase serve --http=127.0.0.1:8090 --dir="${data_dir:-$PWD/pb_data}" --publicDir="$PWD/pb_public" --migrationsDir="$PWD/pb_migrations" --hooksDir="$PWD/pb_hooks"
