#!/bin/sh
# Only build locally, using an explicit allowlist. No host mounts or runtime network.
set -eu
cd "$(dirname "$0")"
unset DOCKER_CONTEXT DOCKER_HOST DOCKER_TLS_VERIFY DOCKER_CERT_PATH BUILDX_BUILDER
socket=/var/run/docker.sock
if [ -S "$HOME/.docker/run/docker.sock" ]; then socket="$HOME/.docker/run/docker.sock"; fi
engine() { docker --host "unix://$socket" "$@"; }
engine version --format '{{.Server.Version}}' >/dev/null
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
python3 -B stage.py "$stage"
image=$(engine build --quiet "$stage")
out=$(mktemp -d ./docker-results.XXXXXXXX)
engine run --rm --read-only --network none --user 65534:65534 --cap-drop ALL \
    --security-opt no-new-privileges --cpus 2 --memory 768m --pids-limit 64 \
    --tmpfs /tmp:rw,nosuid,nodev,noexec,size=128m "$image" > "$out/report.json"
printf 'Linux report saved to %s/report.json\n' "$out"
