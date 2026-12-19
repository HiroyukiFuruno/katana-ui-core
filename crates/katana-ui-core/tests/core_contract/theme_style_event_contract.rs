use katana_ui_core::adapter_contract::{
    AdapterExtension, EventSink, HostHandle, ImeRequest, ImeRequestPhase, NativeDragDropBridge,
};

use katana_ui_core::atom::{Button, Text};

use katana_ui_core::component::{Component, ComponentTree};

use katana_ui_core::event::{
    CommandEvent, DragEvent, EventRoute, PointerEvent, PointerEventKind, UiEvent,
};

use katana_ui_core::interaction::drag_and_drop::{DragData, DropEffect, OS_TEXT_TAG};

use katana_ui_core::layout::{AlignCenter, Alignment, Column, Length, Row};

use katana_ui_core::molecule::Card;

use katana_ui_core::panel::{Panel, PanelRegion};

use katana_ui_core::render_model::{RenderContext, UiNodeId, UiNodeKind, UiTree};

use katana_ui_core::style::{StyleDeclaration, StyleProperty, StyleRule, StyleSheet, StyleValue};

use katana_ui_core::surface::{FrameHandle, PaintRequest, SurfaceMetrics};

use katana_ui_core::theme::{ThemeId, ThemeSnapshot};

use katana_ui_core::window::{WindowCommand, WindowConfig, WindowId, WindowManager, WindowSize};

#[test]
fn pure_rust_components_can_be_composed_with_late_bound_style() {
    let tree = ComponentTree::new(
        Panel::new("Storybook", PanelRegion::Root, ThemeSnapshot::dark())
            .child(Card::new("Actions").child(Button::new("Save").class("primary-action"))),
    )
    .into_tree();
    let button = &tree.root().children()[0].children()[0];
    let calm = StyleSheet::new().rule(StyleRule::class(
        "primary-action",
        vec![StyleDeclaration::new(
            StyleProperty::Background,
            StyleValue::ColorToken("accent".to_string()),
        )],
    ));
    let warning = StyleSheet::new().rule(StyleRule::class(
        "primary-action",
        vec![StyleDeclaration::new(
            StyleProperty::Background,
            StyleValue::ColorToken("warning".to_string()),
        )],
    ));

    assert_eq!(UiNodeKind::Button, button.kind());
    assert_eq!(
        Some(&StyleValue::ColorToken("accent".to_string())),
        calm.resolve(button).value(StyleProperty::Background)
    );
    assert_eq!(
        Some(&StyleValue::ColorToken("warning".to_string())),
        warning.resolve(button).value(StyleProperty::Background)
    );
}

#[test]
fn adapter_boundary_records_events_and_native_drag_lifecycle() {
    let mut sink = EventSink::default();
    let command = UiEvent::Command(CommandEvent {
        target: UiNodeId::new("save-button"),
        command: "save".to_string(),
    });
    sink.emit(command.clone());

    let handle = HostHandle::new("main-window");
    let target = UiNodeId::new("editor");
    let ime = ImeRequest::multiline_commit(target.clone(), "確定", 2);
    let data = DragData::new(OS_TEXT_TAG, serde_json::json!("payload"));
    let start = NativeDragDropBridge::drag_start(target.clone(), data.clone());
    let dropped = NativeDragDropBridge::drop(target.clone(), data, DropEffect::Copy);
    let cancelled = NativeDragDropBridge::cancel(target.clone());

    assert_eq!(&[command], sink.events());
    assert_eq!("main-window", handle.id());
    assert_eq!(ImeRequestPhase::Commit, ime.phase);
    assert_eq!("確定", ime.commit_text);
    assert!(NativeDragDropBridge::is_native_tag(OS_TEXT_TAG));
    assert!(!NativeDragDropBridge::is_native_tag("application/custom"));
    assert!(matches!(
        start,
        UiEvent::Drag(DragEvent::DragStart { source, .. }) if source == target
    ));
    assert!(matches!(
        dropped,
        UiEvent::Drag(DragEvent::Drop {
            effect: DropEffect::Copy,
            ..
        })
    ));
    assert_eq!(2, cancelled.len());
    assert!(matches!(
        &cancelled[0],
        UiEvent::Drag(DragEvent::DragCancel { reason, .. })
            if reason == "keyboard_escape"
    ));
    assert!(matches!(
        &cancelled[1],
        UiEvent::Drag(DragEvent::DragEnd {
            committed: false,
            ..
        })
    ));
}

#[path = "theme_style_event_contract/are_theme_surface.rs"]
mod are_theme_surface;
