use super::{
    KucGlobalAction, KucGlobalActionEvent, KucGlobalActionFocusPolicy, KucGlobalActionTarget,
    KucGlobalActionsPresentation, KucGlobalActionsProjection, KucGlobalShortcut,
};

impl KucGlobalActionTarget {
    #[must_use]
    pub fn from_opaque_bytes(value: impl Into<Vec<u8>>) -> Self {
        Self(value.into().into_boxed_slice())
    }

    pub(in super::super) fn identity(&self) -> String {
        use sha2::{Digest, Sha256};
        format!("kuc.global-action.{}", hex::encode(Sha256::digest(&self.0)))
    }

    /// 現在のroot frameからこの操作を探す不透明なselectorを返す。
    #[must_use]
    pub fn interaction_selector(&self) -> super::super::KucInteractionSelector {
        super::super::KucInteractionSelector::new(
            self.identity(),
            super::super::KucInteractionActionClass::GlobalAction,
        )
    }
}

impl std::fmt::Debug for KucGlobalActionTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KucGlobalActionTarget(..)")
    }
}

impl KucGlobalShortcut {
    #[must_use]
    pub const fn new(key: egui::Key, modifiers: egui::Modifiers) -> Self {
        Self { key, modifiers }
    }
}

impl KucGlobalAction {
    #[must_use]
    pub fn new(
        target: KucGlobalActionTarget,
        label: impl Into<String>,
        shortcut: KucGlobalShortcut,
    ) -> Self {
        Self {
            target,
            label: label.into(),
            shortcut,
            enabled: true,
            focus_policy: KucGlobalActionFocusPolicy::Any,
        }
    }
    /// 他入力欄のfocus時にショートカットを処理するかを指定する。
    #[must_use]
    pub const fn focus_policy(mut self, value: KucGlobalActionFocusPolicy) -> Self {
        self.focus_policy = value;
        self
    }

    #[must_use]
    pub const fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }
}

impl KucGlobalActionsProjection {
    #[must_use]
    pub fn new(menu_label: impl Into<String>) -> Self {
        Self {
            menu_label: menu_label.into(),
            actions: Vec::new(),
            presentation: KucGlobalActionsPresentation::Menu,
        }
    }

    /// 可視メニューを持たず、登録したグローバルショートカットだけを有効にする。
    #[must_use]
    pub fn shortcut_only() -> Self {
        Self {
            menu_label: String::new(),
            actions: Vec::new(),
            presentation: KucGlobalActionsPresentation::ShortcutOnly,
        }
    }

    /// 現在のroot frameからメニューを探すselectorを返す。
    #[must_use]
    pub fn menu_selector(&self) -> super::super::KucInteractionSelector {
        super::super::KucInteractionSelector::new(
            "kuc.global-menu",
            super::super::KucInteractionActionClass::GlobalActionMenu,
        )
    }

    #[must_use]
    pub fn action(mut self, action: KucGlobalAction) -> Self {
        self.actions.push(action);
        self
    }

    pub(in super::super) const fn displays_menu(&self) -> bool {
        matches!(self.presentation, KucGlobalActionsPresentation::Menu)
    }
}

impl KucGlobalActionEvent {
    #[must_use]
    pub fn target(&self) -> KucGlobalActionTarget {
        self.target.clone()
    }
}
