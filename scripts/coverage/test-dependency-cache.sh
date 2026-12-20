#!/bin/bash
set -euo pipefail
# 専用の空 volume だけを使い、通常の検証や共有サーバーは停止しない。
image=${1:?usage: test-dependency-cache.sh COVERAGE_IMAGE}
volume=$(docker volume create)
owner=
cleanup() {
    if [[ -n $owner ]]; then docker rm -f "$owner" >/dev/null; fi
    docker volume rm "$volume" >/dev/null
}
trap cleanup EXIT
args=(--network none --volume "$volume:/var/cache/katana-rust"
      --volume "$PWD/scripts/coverage:/source/scripts/coverage:ro"
      --workdir /source --env KATANA_DOCKER_CACHE=1
      "$image" bash scripts/coverage/with-dependency-cache.sh)
owner=$(docker run -d "${args[@]}" bash -ec 'test -x "$RUSTC_WRAPPER"; echo ready; exec sleep 120')
for _ in {1..50}; do
    if grep -qx ready <<<"$(docker logs "$owner" 2>&1)"; then break; fi
    sleep 0.2
done
grep -qx ready <<<"$(docker logs "$owner" 2>&1)"
docker run --rm "${args[@]}" bash -ec 'test -z "${RUSTC_WRAPPER:-}"'
docker kill "$owner" >/dev/null
docker wait "$owner" >/dev/null
docker rm "$owner" >/dev/null
owner=
docker run --rm "${args[@]}" bash -ec 'test -x "$RUSTC_WRAPPER"'
