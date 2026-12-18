#!/bin/sh
# Use Docker Desktop's local socket only. No host directories are mounted.
set -eu
cd "$(dirname "$0")"
unset DOCKER_CONTEXT DOCKER_HOST DOCKER_TLS_VERIFY DOCKER_CERT_PATH BUILDX_BUILDER
socket=/var/run/docker.sock
if [ -S "$HOME/.docker/run/docker.sock" ]; then socket="$HOME/.docker/run/docker.sock"; fi
local_engine() { docker --host "unix://$socket" "$@"; }
local_engine version --format '{{.Server.Version}}' >/dev/null
image=$(local_engine build --quiet --file Dockerfile .)
out=$(mktemp -d ./docker-results.XXXXXXXX)
local_engine run --rm --read-only --network none --cap-drop ALL \
  --user 65534:65534 --security-opt no-new-privileges \
  --pids-limit 64 --cpus 2 --memory 768m --tmpfs /tmp:rw,nosuid,nodev,noexec,size=128m \
  "$image" > "$out/report.json"
python3 -B unpack.py "$out/report.json"
printf 'Docker results are in %s\n' "$out"
