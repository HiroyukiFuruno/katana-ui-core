use super::{
    RuntimeStructuredUpdate, StartupStateRuntimeState, WindowControlRuntimeState,
    startup_error_label, startup_retry_label, startup_state_retry_event,
    startup_state_set_error_changed,
};

impl WindowControlRuntimeState {
    pub(in crate::visual) fn press_close(&mut self) -> RuntimeStructuredUpdate {
        self.pressed_close = window_control_press_is_close();
        RuntimeStructuredUpdate::new(
            "window_control_press",
            "window_control_pressed",
            window_control_close_label(self.pressed_close),
        )
    }

    pub(in crate::visual) fn focus(&mut self) -> RuntimeStructuredUpdate {
        self.focused = true;
        RuntimeStructuredUpdate::new("window_control_focus", "focus", "focus=Close")
    }

    pub(in crate::visual) fn hover(&mut self) -> RuntimeStructuredUpdate {
        self.hover_visible = window_control_hover_makes_visible();
        RuntimeStructuredUpdate::new(
            "window_control_hover",
            "window_control_visibility_changed",
            window_control_visibility_label(self.hover_visible),
        )
    }

    pub(in crate::visual) fn keyboard_restore(&mut self) -> RuntimeStructuredUpdate {
        self.keyboard_restore = window_control_keyboard_is_restore();
        RuntimeStructuredUpdate::new(
            "window_control_keyboard_restore",
            "window_control_pressed",
            window_control_restore_label(self.keyboard_restore),
        )
    }

    pub(in crate::visual) fn apply_option(&mut self, setting: &str) {
        match setting {
            "window_control.position" => self.position_trailing = true,
            "window_control.size" => self.size_tall = true,
            "window_control.controls" => self.controls_close_only = true,
            "window_control.visibility" => self.visibility_hover = true,
            _ => {}
        }
    }
}

pub(super) fn window_control_press_is_close() -> bool {
    use katana_ui_core::molecule::selection::window_control_button_group::{
        WindowControlButtonGroup, WindowControlButtonGroupAction, WindowControlButtonGroupEvent,
        WindowControlKind,
    };

    let mut group = WindowControlButtonGroup::new("Window controls");
    let events = group.apply_action(WindowControlButtonGroupAction::Press(
        WindowControlKind::Close,
    ));
    events
        == [WindowControlButtonGroupEvent::ControlPressed {
            which: WindowControlKind::Close,
        }]
}

pub(super) fn window_control_hover_makes_visible() -> bool {
    use katana_ui_core::molecule::selection::window_control_button_group::{
        WindowControlButtonGroup, WindowControlButtonGroupAction, WindowControlButtonGroupEvent,
        WindowControlButtonGroupOptions, WindowControlVisibility,
    };

    let mut group =
        WindowControlButtonGroup::new("Window controls").options(WindowControlButtonGroupOptions {
            visibility: WindowControlVisibility::Hover,
            ..WindowControlButtonGroupOptions::default()
        });
    let events = group.apply_action(WindowControlButtonGroupAction::SetHover(true));
    group.state().visible()
        && events == [WindowControlButtonGroupEvent::VisibilityChanged { visible: true }]
}

pub(super) fn window_control_keyboard_is_restore() -> bool {
    use katana_ui_core::molecule::selection::window_control_button_group::{
        WindowControlButtonGroup, WindowControlButtonGroupAction, WindowControlButtonGroupEvent,
        WindowControlKind,
    };

    let mut group = WindowControlButtonGroup::new("Window controls");
    let events = group.apply_action(WindowControlButtonGroupAction::Press(
        WindowControlKind::Restore,
    ));
    events
        == [WindowControlButtonGroupEvent::ControlPressed {
            which: WindowControlKind::Restore,
        }]
}

impl StartupStateRuntimeState {
    pub(in crate::visual) fn preview_error(&mut self) -> RuntimeStructuredUpdate {
        self.error = startup_state_set_error_changed();
        RuntimeStructuredUpdate::new(
            "startup_state_error",
            "startup_state_changed",
            startup_error_label(self.error),
        )
    }

    pub(in crate::visual) fn focus(&mut self) -> RuntimeStructuredUpdate {
        self.focused = true;
        RuntimeStructuredUpdate::new("startup_state_focus", "focus", "focus=retry")
    }

    pub(in crate::visual) fn hover(&mut self) -> RuntimeStructuredUpdate {
        self.hovered = true;
        RuntimeStructuredUpdate::new("startup_state_hover", "hover_start", "hover=retry")
    }

    pub(in crate::visual) fn keyboard_retry(&mut self) -> RuntimeStructuredUpdate {
        self.retried = startup_state_retry_event();
        RuntimeStructuredUpdate::new(
            "startup_state_keyboard_retry",
            "startup_retried",
            startup_retry_label(self.retried),
        )
    }

    pub(in crate::visual) fn apply_option(&mut self, setting: &str) {
        match setting {
            "startup_state.state" => self.error = true,
            "startup_state.retry" => self.retried = true,
            "startup_state.cancel" => self.canceled = true,
            _ => {}
        }
    }
}

pub(super) const fn window_control_close_label(pressed: bool) -> &'static str {
    if pressed {
        "pressed=Close"
    } else {
        "pressed=unknown"
    }
}

pub(super) const fn window_control_visibility_label(visible: bool) -> &'static str {
    if visible {
        "visible=true"
    } else {
        "visible=false"
    }
}

pub(super) const fn window_control_restore_label(restored: bool) -> &'static str {
    if restored {
        "pressed=Restore"
    } else {
        "pressed=unknown"
    }
}
