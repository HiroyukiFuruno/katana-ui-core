# 全量検査の資源確認

coverage、workspace の型検査、native matrix は開始時に Cargo target の利用を確認し、重い検査同士は異なる target でも同時に開始しない。競合中なら終了コード 75 で停止する。停止は target や証跡の削除を意味しない。利用中の処理が終わってから再実行する。この排他は admission 対応の入口を通る処理が対象であり、直接起動した他のプログラムまでは制御しない。

開始前に空き容量と利用可能メモリも確認する。メモリの目安は build 並列数あたり 2 GiB と余裕 1 GiB であり、実際の最大使用量を保証するものではない。Linux では cgroup v2 の階層上限も確認する。測定できない場合は開始しない。

container coverage は、成功した正式 CI で約 76.3 GiB の coverage build 出力を使った実績に余裕を加え、80 GiB の空きを求める。Linux では Docker daemon の保存先も検査する。検証環境に応じた既知の必要量は `KUC_COVERAGE_HOST_MIN_FREE_GIB`、container 内は `KUC_COVERAGE_MIN_FREE_GIB`、native matrix は `KUC_NATIVE_MIN_FREE_GIB` で指定できる。実際の使用量は変動するため、ログや証跡を保存する別 filesystem の空きも確認する。

不足時は他の重い検査が終了していることを確認し、既存の安全なクリーンアップ手順で再生成可能な未使用 cache を整理する。使用中の target と必要な証跡は保持する。
