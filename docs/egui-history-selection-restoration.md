# 保持型rootでhost履歴とUI選択を復元する

本文とUndo/Redo履歴はhostが所有し、フォーカス・方向付き選択・wrap affinity・縦移動の希望columnはKUCが所有する。hostは`KucUiSelectionSnapshot`を本文の履歴項目と一緒に保存し、その内部を再構築しない。

## 通常のコマンドによるUndo/Redo

1. 確定したrootの`ui_selection_before_input()`、またはframeの`ui_selection_after_input()`からsnapshotを保存する。`availability()`と`snapshot()`はそれぞれ現在の利用可否と確定済みの保存可能な状態を表す。破棄passやIME編集中のobservationを保存可能と扱わない。
2. ContextMenuやtoolbarの型付きイベントを確定frameから一回だけ転送する。hostが履歴の復元候補となる本文を投影し、同じrootと文書identityを維持する。
3. 保存snapshotから新しい`restore_request()`を作り、`restore_ui_selection_once()`を呼ぶ。直前のtoolbar操作で現在の本文がUnfocusedでも、正当な復元要求はKUC内部のフォーカス復帰を伴って処理される。hostから本文を再クリックしたり、eguiのfocus IDを複製したりする必要はない。
4. 復元成功後にhostの履歴位置を確定する。失敗した場合はhostの本文投影と保存済みUI状態を元のtransactionへ戻し、履歴位置を進めない。

以前のsnapshotを現在のobservationとして代用しない。復元後は新しいobservationを取得して確認する。同じsnapshotは履歴として保存し続けられるが、一つのrestore requestは一回だけ使用できる。

## 同じRawInput batchの途中で履歴を復元する

Undo/Redoキーの後に同じbatch内のText入力が続く場合は、`KucOrderedHistoryPort`を使用する。hostは要求に対して本文のpresentationとopaque selectionのrestore requestを一つの`KucOrderedHistoryResponse`で返す。KUCは後続入力の前に両者を検証・適用する。後続入力が始まってから外部の後処理で本文だけを差し替えない。

## 拒否と保護

- root、文書内容または文書identityが一致しなければ拒否する。
- 未確定・破棄pass、要求の再使用、readonly、disabled、hidden、IME composition中は拒否する。
- `Unfocused`を受け入れるのは有効なsnapshotからの復元経路だけであり、通常の入力やsnapshot生成のフォーカス条件は変更しない。

## 自動回帰

- `host_root_factory_tests/history_menu_contract.rs`: 日本語とVS16付き⭐️を含む本文、ContextMenuによる変更、toolbar Undo/Redo、body clickなしの方向付きopaque UI復元、一回転送、復元失敗時のrollback。
- `host_root_factory_tests/ordered_history_contract.rs`: 公開focus requestと実frame、同じbatchのUndo/Redo→Text、stale response、response再使用、discard retry。
- `tests/egui_ui_selection_snapshot_contract.rs`: root/文書/readonly/disabled/hidden/provisionalの拒否、拒否でrequestを消費しないこと、方向付き選択・希望column。

個別回帰の追加だけを公開完了とせず、全体build/test/lint/strict coverageとregistry取得版で確認する。
