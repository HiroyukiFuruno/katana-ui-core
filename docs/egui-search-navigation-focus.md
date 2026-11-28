# 検索ナビゲーションのフォーカス範囲

保持型の検索バーは既定で `QueryFocused` です。Find にフォーカスがある場合だけ Enter / Shift+Enter が次 / 前の一致へ移動し、Arrow と Escape も従来どおり Find 限定です。

Replace または本文の保持型テキスト入力にフォーカスがある間も Enter / Shift+Enter で検索を移動させる host は、構成済みの公開 presentation に opt-in を設定します。

```rust
use katana_ui_core::egui::text_command_surface::SearchNavigationFocusScope;

search_presentation.navigation_focus_scope =
    SearchNavigationFocusScope::AnyTextInputFocused;
```

この範囲で処理されるのは、有効な一致があり navigation が利用可能な場合の Enter / Shift+Enter だけです。検索バー非表示・一致ゼロ・無効化・IME の同一 RawInput では入力を奪いません。
