# リリース手順

## 方針

`release/vX.Y.Z` から `master` への Pull Request（PR）を作成し、PR の必須検査・レビュー・証跡を同じ候補 SHA に結び付ける。PR merge 後の `Release` workflow は、その merge commit を immutable candidate として、公開前に再照合してから tag、GitHub Release、crates.io 公開へ進む。

## 1. PR 検査とレビュー

1. `release/vX.Y.Z` を `master` へ Draft PR として作成する。Draft のままレビューを実行し、全 review thread に reply/resolve する。
2. `release-preflight` は `master` 向け PR の `pull_request` event で実行される（この workflow に `workflow_dispatch` はない）。release ブランチでは `fmt-check`、`ast-lint`、`just VERSION=vX.Y.Z release-check` を実行し、通常の PR では `just check` を実行する。
3. Draft の検査を確認した後に Ready for review へ昇格し、正式 CI 7 件を対象 PR head SHA で成功させる。必須 check は `Test and Build (macos-latest)`、`Test and Build (ubuntu-24.04)`、`Test and Build (windows-latest)`、`Compile contract (macos-latest)`、`Compile contract (ubuntu-24.04)`、`Compile contract (windows-latest)`、`preflight` とする。PR head SHA に対応しない古い成功を合格扱いにしない。
4. P0/P1 指摘がなく、未解決 thread がなく、正式 CI 7 件が成功したことを確認してから merge する。

## 2. release-check 証跡の作成と照合

release PR の `release-preflight` 成功時だけ、`kuc-release-check-evidence` artifact が作成される。証跡には source SHA、PR preflight の synthetic merge tested SHA、PR preflight の synthetic merge tree を入力にした全 tracked input（`ci/release-evidence/` 除外）の content digest、Ubuntu/arch/rustc/just/cargo-llvm-cov/font/package/coverage image の環境 identity、issuer、期限が含まれる。

merge 後の `Release` workflow は次を順に確認する。

- `candidate-admission` が、同じ repository の merged release PR、`master` base、source SHA、review receipt、必須 CI を検証する。
- `release` が merge commit SHA を checkout し、gate manifest の SHA と unresolved review thread 数を検証する。
- `release-preflight` の成功 run から artifact と GitHub Actions run metadata を取得し、workflow path、repository、PR event、release branch、成功 conclusion、run ID、source SHA、期限、issuer を照合する。
- 現在の publication tree と PR preflight の synthetic merge tree の digest を再計算し、証跡の digest と一致させる。source SHA は source run metadata と merged PR head SHA の一致として別に検証する。source/test/fixture/lockfile/script/workflow/toolchain の変更も不一致になる。

すべて一致した場合だけ `release-target-check` と crates.io 未公開確認へ進む。required check、review、version、publication の境界を artifact の再利用で省略してはならない。証跡が欠損・期限切れ・改ざん・dirty、不明 issuer、run/source SHA/digest 不一致の場合、`Release` は fail-closed で停止し、post-merge の `release-check` を自動再実行しない。artifact に記録された environment identity は証跡情報として保持されるが、merge 後の verifier は現行 runner の environment identity を再照合しない。

## 3. 公開順序

照合済みの `Release` workflow は次の順で実行する。

1. `release-target-check` と crates.io 未公開確認
2. 3 OS の native tool artifact の source/binary identity 確認
3. merge commit と一致する release tag 作成
4. GitHub Release 作成・native tool archive 添付
5. OIDC Trusted Publishing で `katana-ui-core` だけを crates.io へ公開し、registry 反映を確認
6. GitHub Release 公開後、条件を満たす merged release branch を cleanup

## 4. 不一致・失敗時の復旧

1. まず失敗した `Release` run の job log と、候補の merge SHA・PR head SHA・対象 PR 番号を保存する。証跡不一致のまま tag、GitHub Release、publish を手動で進めない。
2. PR head SHA が正しく、artifact の欠損または一時的な取得失敗だけなら、同じ release PR の `release-preflight` 成功 run を GitHub Actions から再実行し、`kuc-release-check-evidence` を取得できることを確認する。その後、同じ merge event の `Release` failed run を再実行する。
3. merge tree と digest、source SHA、run metadata のいずれかが異なる場合は、古い証跡を使わない。候補の変更内容と PR head/base の状態を修正し、必要な検査・レビュー・merge を新しい candidate SHA でやり直す。失敗した candidate の tag や公開物を再利用しない。
4. tag と GitHub Release 作成後に crates.io 公開だけが失敗した場合に限り、既存の単一 crate tag を入力して `Release Publish Retry` (`workflow_dispatch`) を使う。これは release-check や証跡照合の代替ではなく、未公開 crate の publish 復旧専用である。旧分割 crate tag は拒否される。

## 5. 認証と禁止事項

公開は crates.io Trusted Publishing の短期 OIDC token のみを使う。長期 `CARGO_REGISTRY_TOKEN`、`cargo login`、ローカル `cargo publish`、master からの手動 `release-preflight` dispatch、証跡不一致の手動 skip は行わない。
