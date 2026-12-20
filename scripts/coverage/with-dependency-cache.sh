#!/bin/bash
set -euo pipefail

# 共有できるのはコンパイル結果だけ。サーバーとソケットはコンテナ単位に閉じる。
root=/var/cache/katana-rust
if [[ ${KATANA_DOCKER_CACHE:-0} != 1 || ! -w $root || -n ${RUSTC_WRAPPER:-} ||
      -n ${CARGO_BUILD_RUSTC_WRAPPER:-} || -n ${CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:-} ||
      -n ${RUSTC_WORKSPACE_WRAPPER:-} || -n ${SCCACHE_DIR:-} ]]; then
    exec "$@"
fi
if ! command -v sccache >/dev/null || ! command -v flock >/dev/null; then
    exec "$@"
fi
# sccache は同じローカル領域に複数のサーバーから同時書き込みできない。
exec 9>"$root/.lock"
if ! flock -n 9; then
    echo "Dependency cache busy, proceeding without it." >&2
    exec 9>&-
    exec "$@"
fi
export SCCACHE_DIR="$root/objects" SCCACHE_CACHE_SIZE=512M
socket_dir=$(mktemp -d /tmp/katana-rust.XXXXXXXX)
export SCCACHE_SERVER_UDS="$socket_dir/server.sock"
export SCCACHE_CONF=/dev/null
export SCCACHE_IDLE_TIMEOUT=0
sccache --start-server
finish() {
    sccache --show-stats >&2 || echo "Cache statistics unavailable." >&2
    sccache --stop-server >/dev/null || echo "Container cache server already stopped." >&2
}
trap finish EXIT
# cargo-llvm-cov は既存の wrapper に計測フラグを付けて委譲する。
export RUSTC_WRAPPER="$PWD/scripts/coverage/registry-rustc.sh"
"$@"
