use crate::molecule::RgbaColor;

#[path = "types/identifiers.rs"]
mod identifiers;
pub use identifiers::{TabStripGroupTarget, TabStripSwatchTarget, TabStripTabTarget, TabStripText};

/// Localized presentation for one generic icon-only control.
pub struct TabStripControlPresentation {
    pub(crate) tooltip: TabStripText,
    pub(crate) accessibility_label: TabStripText,
}

/// Localized presentation for the navigation controls of a generic tab strip.
pub struct TabStripNavigationPresentation {
    pub(crate) previous: TabStripControlPresentation,
    pub(crate) next: TabStripControlPresentation,
    pub(crate) overflow: Option<TabStripControlPresentation>,
}

/// Generic retained horizontal-scroll presentation for one tab strip revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TabStripScrollPresentation {
    pub(crate) request_active_reveal: bool,
}

#[path = "types/capabilities.rs"]
mod capabilities;
pub use capabilities::{
    TabStripDropPolicy, TabStripGroupCapabilities, TabStripSurfaceCapabilities,
    TabStripTabCapabilities,
};

/// One host-issued group swatch. KUC maps it to a private visual palette.
pub struct TabStripSwatchDescriptor {
    pub(crate) target: TabStripSwatchTarget,
    pub(crate) display_color: RgbaColor,
    pub(crate) selected: bool,
    pub(crate) accessibility_label: Option<TabStripText>,
}

/// Generic, non-wire operation associated with one tab-strip overlay entry.
/// The parent tab or group supplies the implicit opaque target when the route
/// table is built; cross-target operations carry only the additional target.
pub enum TabStripMenuOperation {
    RequestClose,
    CloseOthers,
    CloseAll,
    CloseToLeft,
    CloseToRight,
    RestoreClosed,
    SetPinned(bool),
    CreateGroup,
    MoveToGroup(TabStripGroupTarget),
    RemoveFromGroup,
    Ungroup,
    CloseGroup,
    Recolor(TabStripSwatchTarget),
}

/// One non-wire retained overlay entry. An entry with children is a submenu;
/// labels and tree position are presentation only and never select an action.
pub struct TabStripMenuEntry {
    pub(crate) label: TabStripText,
    pub(crate) accessibility_label: TabStripText,
    pub(crate) separator: bool,
    pub(crate) enabled: bool,
    pub(crate) checked: bool,
    pub(crate) operation: Option<TabStripMenuOperation>,
    pub(crate) children: Vec<Self>,
}

/// Host-projected context-menu entries for one tab. Absence means no menu route
/// exists for that tab; KUC must not infer menu contents from capabilities.
#[derive(Default)]
pub struct TabStripContextMenuPresentation {
    pub(crate) entries: Vec<TabStripMenuEntry>,
}

/// 名前の通知タイミング。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabStripRenamePolicy {
    #[default]
    OnSubmit,
    OnChange,
}

/// Host-projected group-popup presentation. Opening, focus, submenu state, and
/// dismissal are retained inside KUC; `rename_placeholder` only authorizes the
/// KUC-private inline rename sub-state for this accepted projection.
pub struct TabStripGroupPopupPresentation {
    pub(crate) rename_placeholder: Option<TabStripText>,
    pub(crate) request_inline_rename: bool,
    pub(crate) rename_policy: TabStripRenamePolicy,
    pub(crate) entries: Vec<TabStripMenuEntry>,
}

/// Generic projected tab descriptor. The owned presentation text is not
/// exposed through Debug or serialization; KUC alone reads it during render.
pub struct TabStripTabDescriptor {
    pub(crate) target: TabStripTabTarget,
    pub(crate) label: TabStripText,
    pub(crate) tooltip: Option<TabStripText>,
    pub(crate) accessibility_label: Option<TabStripText>,
    pub(crate) capabilities: TabStripTabCapabilities,
    pub(crate) trailing_control: Option<TabStripControlPresentation>,
    pub(crate) context_menu: Option<TabStripContextMenuPresentation>,
}

/// グループのヘッダーと所属タブへ適用する独立した表示色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabStripGroupColorPresentation {
    pub(crate) marker: RgbaColor,
    pub(crate) background: RgbaColor,
    pub(crate) collapsed_background: RgbaColor,
    pub(crate) member: RgbaColor,
}

/// Generic nested projected group descriptor.
pub struct TabStripGroupDescriptor {
    pub(crate) target: TabStripGroupTarget,
    pub(crate) label: TabStripText,
    pub(crate) accessibility_label: Option<TabStripText>,
    pub(crate) capabilities: TabStripGroupCapabilities,
    pub(crate) swatches: Vec<TabStripSwatchDescriptor>,
    pub(crate) color_presentation: Option<TabStripGroupColorPresentation>,
    pub(crate) tabs: Vec<TabStripTabDescriptor>,
    pub(crate) groups: Vec<TabStripGroupDescriptor>,
    pub(crate) popup: Option<TabStripGroupPopupPresentation>,
}

/// Generic tab-strip projection. It is intentionally not serializable.
pub struct TabStripProjection {
    pub(crate) revision: u64,
    pub(crate) correlation: TabStripCorrelation,
    pub(crate) groups: Vec<TabStripGroupDescriptor>,
    pub(crate) tabs: Vec<TabStripTabDescriptor>,
    /// Root occurrences in host-provided presentation order.
    pub(crate) root_items: Vec<TabStripRootItem>,
    pub(crate) capabilities: TabStripSurfaceCapabilities,
    pub(crate) navigation: Option<TabStripNavigationPresentation>,
    pub(crate) scroll_presentation: TabStripScrollPresentation,
    pub(crate) drop_policy: TabStripDropPolicy,
}

/// One root-level occurrence in a tab strip. The index refers to the matching
/// item in [`TabStripProjection::tab`] or [`TabStripProjection::group`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabStripRootItem {
    Tab(usize),
    Group(usize),
}

/// Opaque correlation token for one projection revision.
#[derive(Clone, PartialEq, Eq)]
pub struct TabStripCorrelation {
    pub(crate) payload: Box<[u8]>,
}

/// Non-wire lease consumed by the KUC retained root integration.
///
/// Constructing a lease alone does not mount a strip or authorize a state
/// change. Only an `EguiTextCommandSurfaceHostProjectionLease` consumes it.
pub struct TabStripProjectionLease {
    pub(crate) projection: TabStripProjection,
    pub(crate) proposal_port:
        Option<super::super::tab_strip_proposal_port::TabStripProposalPortHandle>,
}

#[path = "types/tab_strip_group_color.rs"]
mod tab_strip_group_color;

#[path = "tab_capabilities.rs"]
mod tab_capabilities;
#[path = "targets.rs"]
mod targets;

#[path = "group_capabilities.rs"]
mod group_capabilities;
#[path = "menu_entries.rs"]
mod menu_entries;

#[path = "popup.rs"]
mod popup;

#[path = "descriptors.rs"]
mod descriptors;
#[path = "projection.rs"]
mod projection;
