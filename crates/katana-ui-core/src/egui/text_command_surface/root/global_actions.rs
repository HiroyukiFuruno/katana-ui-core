use serde::Serialize;

/// hostが発行するグローバル操作の不透明な識別子。
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct KucGlobalActionTarget(Box<[u8]>);

/// 修飾キーを完全一致で照合するショートカット。primaryはcommandを使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KucGlobalShortcut {
    key: egui::Key,
    modifiers: egui::Modifiers,
}

/// グローバルショートカットと入力focusの競合方針。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KucGlobalActionFocusPolicy {
    /// 他の入力欄やmodal上でもショートカットを処理する。
    #[default]
    Any,
    /// 他入力へのfocus時や同frameのprimary押下時は処理しない。
    DocumentOnly,
}

/// 同じrootのグローバル操作。表示とキー処理はKUCが保持する。
pub struct KucGlobalAction {
    pub(super) target: KucGlobalActionTarget,
    pub(super) label: String,
    pub(super) shortcut: KucGlobalShortcut,
    pub(super) enabled: bool,
    focus_policy: KucGlobalActionFocusPolicy,
}

/// hostが投影するグローバルメニューと操作。
pub struct KucGlobalActionsProjection {
    pub(super) menu_label: String,
    pub(super) actions: Vec<KucGlobalAction>,
    presentation: KucGlobalActionsPresentation,
}

/// グローバル操作の可視化方針。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KucGlobalActionsPresentation {
    /// 操作を開くためのグローバルメニューを描画する。
    #[default]
    Menu,
    /// キー操作だけを有効にし、メニュー・hit area・AX項目を描画しない。
    ShortcutOnly,
}

/// hostの識別子を不透明なまま返す操作通知。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KucGlobalActionEvent {
    pub(super) target: KucGlobalActionTarget,
}

impl KucGlobalActionsProjection {
    pub(super) fn consume_shortcut(
        &self,
        ui: &mut egui::Ui,
        blocked: bool,
        document_focus: Option<egui::Id>,
    ) -> Vec<KucGlobalActionEvent> {
        if blocked
            || ui.input(|i| {
                i.events
                    .iter()
                    .any(|event| matches!(event, egui::Event::Ime(_)))
            })
        {
            return Vec::new();
        }
        let pointer_focus_change = ui.input(|input| {
            input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::PointerButton {
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        ..
                    }
                )
            })
        });
        self.actions
            .iter()
            .filter(|action| {
                action.enabled
                    && (action.focus_policy == KucGlobalActionFocusPolicy::Any
                        || (!pointer_focus_change && ui.memory(|m| m.focused().is_none_or(|id| Some(id) == document_focus))))
                    && ui.input_mut(|input| {
                        let mut matched = false;
                        input.events.retain(|event| {
                            let selected = matches!(event, egui::Event::Key { key, modifiers, pressed: true, .. } if *key == action.shortcut.key && modifiers.matches_exact(action.shortcut.modifiers));
                            matched |= selected;
                            !selected
                        });
                        matched
                    })
            })
            .map(|action| KucGlobalActionEvent {
                    target: action.target.clone(),
            })
            .collect()
    }
}

#[path = "global_actions/global_kuc_action.rs"]
mod global_kuc_action;
