use katana_ui_core::render_model::UiNodeKind;

pub(super) fn label_for(kind: UiNodeKind) -> &'static str {
    atom_label(kind)
        .or_else(|| component_label(kind))
        .or_else(|| layout_label(kind))
        .unwrap_or("node")
}

fn atom_label(kind: UiNodeKind) -> Option<&'static str> {
    match kind {
        UiNodeKind::Button | UiNodeKind::TextButton | UiNodeKind::IconTextButton => "button action",
        UiNodeKind::SvgButton => "svg icon action",
        UiNodeKind::Chip => "chip filter",
        UiNodeKind::Input => "input value",
        UiNodeKind::TextArea => "textarea value",
        UiNodeKind::SelectBox => "select option",
        UiNodeKind::Checkbox => "checkbox state",
        UiNodeKind::Radio => "radio choice",
        UiNodeKind::Toggle => "toggle state",
        UiNodeKind::Badge => "badge status",
        UiNodeKind::Divider => "divider line",
        UiNodeKind::Spacer => "layout space",
        UiNodeKind::KeyCap => "shortcut key",
        UiNodeKind::Skeleton => "skeleton placeholder",
        UiNodeKind::LoadingDots => "loading dots",
        UiNodeKind::Spinner => "spinner loading",
        UiNodeKind::ProgressBar => "progress",
        UiNodeKind::ColorSwatch => "color swatch",
        UiNodeKind::SlideControl => "slider value",
        UiNodeKind::NotificationToast => "toast dismiss",
        UiNodeKind::Banner => "banner alert",
        _ => return None,
    }
    .into()
}

fn component_label(kind: UiNodeKind) -> Option<&'static str> {
    match kind {
        UiNodeKind::ToastStackManager => "toast stack",
        UiNodeKind::Popover => "popover layer",
        UiNodeKind::HoverCard => "hover card layer",
        UiNodeKind::Tooltip => "tooltip layer",
        UiNodeKind::AttachmentChip => "attachment chip",
        UiNodeKind::ChipGroup => "chip group",
        UiNodeKind::DiagnosticsList => "diagnostics list",
        UiNodeKind::EmptyState => "empty state",
        UiNodeKind::Modal => "modal layer",
        UiNodeKind::ModalOverlay => "modal overlay",
        UiNodeKind::CodeDiff => "+/- diff",
        UiNodeKind::ColorPicker => "rgba picker",
        UiNodeKind::TreeView => "tree nodes",
        UiNodeKind::ContextMenu => "context menu",
        UiNodeKind::CommandPalette => "command list",
        UiNodeKind::CommandResultRow => "command result",
        UiNodeKind::DynamicArrayEditor => "array edit",
        UiNodeKind::Text => "text content",
        UiNodeKind::Icon => "icon glyph",
        UiNodeKind::Card => "card surface",
        UiNodeKind::List => "list rows",
        UiNodeKind::Menu => "menu items",
        UiNodeKind::Tabs => "tabs switch",
        UiNodeKind::CloseableTabStrip => "closeable tabs",
        UiNodeKind::CloseableTab => "closeable tab",
        UiNodeKind::Toolbar => "toolbar tools",
        UiNodeKind::FormField => "field group",
        UiNodeKind::Breadcrumb => "breadcrumb path",
        UiNodeKind::Accordion => "accordion panel",
        UiNodeKind::ComboBox => "combo input",
        UiNodeKind::MenuButton => "menu trigger",
        UiNodeKind::SearchBox => "search query",
        UiNodeKind::SearchControlStrip => "search controls",
        UiNodeKind::SegmentedToggle => "segments",
        UiNodeKind::SelectionList => "select list",
        UiNodeKind::SideMenu => "side menu",
        UiNodeKind::StatusBar => "status line",
        UiNodeKind::ShortcutCombo => "shortcut combo",
        UiNodeKind::ShortcutCheatsheet => "shortcut help",
        UiNodeKind::SettingsList => "settings list",
        UiNodeKind::CollapsiblePanel => "collapsible panel",
        _ => return virtualization_label(kind),
    }
    .into()
}

fn virtualization_label(kind: UiNodeKind) -> Option<&'static str> {
    match kind {
        UiNodeKind::VirtualizedList => "virtual rows",
        UiNodeKind::VirtualizedTree => "virtual tree",
        UiNodeKind::SkeletonCluster => "skeleton cluster",
        UiNodeKind::MotionPrimitive => "motion primitive",
        UiNodeKind::WindowControlButtonGroup => "window controls",
        UiNodeKind::StartupStatePanel => "startup state",
        _ => return None,
    }
    .into()
}

fn layout_label(kind: UiNodeKind) -> Option<&'static str> {
    match kind {
        UiNodeKind::Row => "row layout",
        UiNodeKind::Column => "column layout",
        UiNodeKind::Stack => "stack layout",
        UiNodeKind::Grid => "grid layout",
        UiNodeKind::ScrollArea => "scroll area",
        UiNodeKind::SplitPane => "split pane",
        UiNodeKind::AlignCenter => "align center",
        UiNodeKind::Panel => "panel surface",
        _ => return None,
    }
    .into()
}
