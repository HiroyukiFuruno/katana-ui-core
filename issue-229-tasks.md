# Issue 229

- [x] 両公開ホストから描画と同じ設定でセル行数を計測する。
- [x] 折り返し境界、改行、複数文字種の描画との一致を自動検証する（Cargo regression session 41348、終了コード 0）。
- [ ] 依存関係と既存品質ゲートを確認する。cargo outdated --workspace は更新対象なし、raster-host-contract / fmt-check は終了コード 0。局所 LCOV session 89320 は終了コード 0、両新規メソッドの実行行に到達。開始時に既存 target の clean が CACHEDIR.TAG 不足で拒否されており、正式全量計測には使わない。
- [ ] release-local-verification session 65170 は AST lint のテスト関数 59 行で終了コード 1。テスト分割後の AST lint と描画回帰は sessions 81615 / 26515 とも終了コード 0。候補固定後にリリース用検証を再実行する。
- [ ] Draft PR、レビュー、CI、正式公開、registry検証、Issue Close、整理を完了する。
