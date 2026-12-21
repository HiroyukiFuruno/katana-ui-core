#!/bin/bash
set -eu

# 計測フラグが付いたコンパイルと自作コードは、そのまま実際のコンパイラへ渡す。
case ${CARGO_MANIFEST_DIR:-} in
    "$CARGO_HOME"/registry/src/index.crates.io-*/*) ;;
    *) exec "$@" ;;
esac
[[ -z ${CARGO_PRIMARY_PACKAGE:-} ]] || exec "$@"
previous='' name='' library=''
for arg in "$@"; do
    case $arg in
        *instrument-coverage*|incremental=*|-Cincremental=*) exec "$@" ;;
    esac
    case $previous in
        --crate-name) name=$arg ;;
        --crate-type) [[ $arg == lib || $arg == rlib ]] && library=yes ;;
    esac
    previous=$arg
done
[[ -n $name && -n $library ]] || exec "$@"
exec sccache "$@"
