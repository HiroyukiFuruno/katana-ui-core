# リリース工程の状態ゲート

手動の完了チェックではなく、Git・実行結果・GitHubから状態を算出する。

| 状態 | 根拠 | 必須となる工程 |
| --- | --- | --- |
| 未コミット差分なし | 変更・未追跡ファイルを含む実際のGit状態 | 証跡生成、Ready、マージ、公開 |
| 局所検証済み | 固定パイプラインの実終了結果、実行前後の入力指紋、実行環境 | Ready、全量CI開始、マージ、公開 |
| レビュー済み | 現在のPR headへの信頼済みBotのレビュー完了と、未解決thread 0件 | Ready、全量CI開始、マージ、公開 |
| 全量CI済み | 同じPR headの必須7チェックと実行元workflowの成功 | マージ、公開 |

`ci/local-verification.json` は `just release-local-verification` が実行結果から作る。入力指紋はソース・テスト・依存lock・設定・検査スクリプトを含む。文書と一時証跡、および自己参照になるこのreceiptは指紋から除く。未知の追跡ファイルは既定で含める。ReadyとマージではローカルのRust/Cargo・profile等の実行環境も照合する。

receipt自体の追記でテスト結果を失効させないため、対象コードを先に署名コミットし、検証後にreceiptを同じリリースコミットへamendする。Readyとマージでは、最終的なローカルHEADとGitHubのPR headが一致しなければ進めない。

通常の修正と局所テストは未コミットのまま実行できる。工程を進める資格となる証跡だけを、固定したclean候補から生成する。

```sh
rtk proxy just release-local-verification
# 生成されたreceiptを確認し、同じ署名コミットへamendしてDraft PRへpushする。
# Draftのレビューと各指摘へのreply/resolveを完了する。
rtk proxy just release-state 163
rtk proxy just release-ready 163
# 最新headの必須CI成功後に実行する。
rtk proxy just release-merge 163
```

局所検証からマージまでは同じ実行環境を使う。環境や入力が変わった場合は証跡を作り直す。失敗・欠落・不一致を手動booleanで成功へ変更する入口は設けない。

Draftでは通常三OS・native三OS・厳格preflightの入口で未通過とし、レビュー完了とReady化の後に必須7件を実行する。merge後のpush起動とReleaseのnative検査は重複させない。

全量CIは局所receiptで省略しない。CIはOSをまたぐ局所検証の資格を入力指紋で照合した上で、その環境の必須検査をすべて実行する。レビュー・CIはPR headへ、ビルド・公開は実際のイベントのcheckout SHAへ結び付け、merge SHAとPR headを混同しない。

公開Actionsも`candidate-admission`を通過するまでnative検査・ビルド・公開へ進めない。手動起動による公開も、現在のmerge SHAに対応するレビュー済みrelease PRと同じ必須CIを要求する。独立した手動のrelease-preflight品質検査は維持する。
