# Docker の外部依存キャッシュ

ローカルの通常の coverage は、Linux の CPU と実行 UID ごとに専用の Docker volume を使う。
信頼済みの作業コピーでのみ使用する。CI、明示的な再利用、固定条件での比較では新たに共有領域を渡さない。
未確認の変更を検証する場合は起動前に `KATANA_DOCKER_CACHE=0` を設定する。
Cargo の取得物と target は従来どおり別に管理する。

`cargo-llvm-cov` が計測フラグを設定した後で、既存のラッパーに処理を渡す。
crates.io 由来の非計測ライブラリだけを sccache で扱う。
排他を取得できないときは通常のコンパイルを行う。
コンテナごとに専用ソケットを使用する。実行終了時の統計は標準エラーで確認できる。
並行実行と中断後の再取得はリポジトリ直下から
`bash scripts/coverage/test-dependency-cache.sh <ビルド済みのcoverageイメージ>` で検査する。

## 上限の測定

Linux aarch64、Rust 1.100.1、sccache 0.22.0、3 CPU、4 GiB メモリで測定した。
固定 lockfile、オフライン、dev debug=0、incremental=0 で毎回空の target を使い、
`cargo build --frozen -p katana-ui-core --lib --all-features` と別の Rust ツールのビルドを交互に2周した。
128 MiB では2周目のライブラリのヒットが3/156、256 MiB では156/156だった。
後者の共有領域は177,800 KiBで、ライブラリの所要時間は48.6秒から22.4秒になった。

さらに同じ Rust ライブラリを cargo-llvm-cov 0.8.7 の show-env でビルドし、通常ビルドとの切り替えを検証した。
256 MiB では通常ビルドへ戻したときも再度計測付きに変えたときも 0/156 になった。
両方のキャッシュと別ツールで 325 MiB を使用したため、上限には 512 MiB を採用した。
この比較はライブラリ単体が対象であり、全量 coverage の時間や全プロジェクトのピークは未測定。
