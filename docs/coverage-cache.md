# coverage cache の保持と回収

通常のcoverageは固定名の `kuc-coverage-target` と `kuc-coverage-cargo-registry` を再利用する。実行前に最終使用時刻を `tmp/maintenance/coverage-volume-usage.json` に記録する。キャッシュは再生成可能であり、未参照でも自動期限削除しない。容量不足時や検証終了後に以下の手順で回収する。

1. `just coverage-volume-preview` で所有する2volumeの容量、最終使用、停止中を含む参照コンテナを確認する。
2. `just coverage-volume-clean` で未参照の所有volumeのみ削除する。使用中のCargo/coverageがある場合はguardが終了コード75で拒否する。Dockerの参照保護も有効にし、forceや全体pruneは使わない。
3. 次回のcoverageでDockerとCargoが必要データを再生成する。削除後も `just VERSION=vX.Y.Z release-check` のstrict coverage 100%とsummary出力は必須である。

ホストの `tmp` / target にある検査ログ・LCOV・summaryはvolume削除対象に含めない。既存ephemeral cleanupは成功済みcoverageのbuild出力だけを整理し、今回のvolume管理とは別の契約を維持する。


## 検査中のhost targetの保護

`cargo_guard.py`はrepository内の排他lockに加え、targetのcanonical pathをSHA-256で識別するsidecar leaseを取得する。leaseはtargetの外に保持するため、整理対象のファイル自身をlockにして途中で消失する問題を避ける。

Unixでは`~/.cache/katana/target-leases/<sha256>.lock`、Windowsではuser profileの`AppData/Local/KatanA/target-leases/<sha256>.lock`を使う。検査は共有lease、整理は排他leaseを取得し、使用中の整理は終了75で拒否する。`CARGO_TARGET_DIR`と明示`--target-dir`も同じcanonical targetへ対応する。KUCの実行・整理と、同じlease protocolを使う共有cache整理が協調する。

既存の`python3 scripts/test_cargo_guard.py`で、独立processの排他leaseが新しい検査を待たせること、稼働中の検査の共有leaseを整理側が取得できないこと、release後の再開、child exit codeとsignal転送を実検証する。fixtureのtargetとleaseはテスト自身が管理し、実検査のtargetへcleanを発行しない。
