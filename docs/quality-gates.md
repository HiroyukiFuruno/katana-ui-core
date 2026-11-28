# 品質ゲート

公開前に既存の `just check`、`just VERSION=vX.Y.Z release-check` を通す。検査対象、coverage 100%、数値化したUI契約の基準を維持する。公開後はregistry取得版だけで公開APIを検証する。

## 長さ違反の分割と検出回帰

KAL 0.5.4のsource_roots・閾値（ファイル300行／関数50行）を維持し、意味を持つ通常のhelper関数とmoduleへ責務を分割する。巨大な実行時dispatchを式macroやincludeへ移して検出から隠す変更は認めない。

`just ast-lint` は通常の `kal check` に加え、`assert-runtime-macro-length.py` で長い実行時dispatch macroを拒否し、`test-kal-length-gate.py` で外部テストmodule宣言の後にある本番関数・ファイル長の違反が検出されることを確認する。設定を下げず、検査入力もrepository内の一時領域に限定し検査後に回収する。

検証記録は対象版・feature構成・コマンド・終了コード・ログを結び付ける。`egui`を変更した場合、既定featureだけのcheckをeguiの検証証跡にしない。
