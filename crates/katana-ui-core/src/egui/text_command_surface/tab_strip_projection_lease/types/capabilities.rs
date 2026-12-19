/// タブの挿入位置を決める方法。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabStripDropPolicy {
    #[default]
    Region,
    NearestGhostCenter,
}

/// Generic tab capabilities used by the renderer and route table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TabStripTabCapabilities {
    pub(crate) active: bool,
    pub(crate) dirty: bool,
    pub(crate) pinned: bool,
    pub(crate) selectable: bool,
    pub(crate) closeable: bool,
    pub(crate) draggable: bool,
    pub(crate) accepts_tab_drop: bool,
    pub(crate) groupable: bool,
    pub(crate) virtual_tab: bool,
}

/// Generic group capabilities used by the renderer and route table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TabStripGroupCapabilities {
    pub(crate) collapsed: bool,
    pub(crate) collapsible: bool,
    pub(crate) menu_available: bool,
    pub(crate) renamable: bool,
    pub(crate) recolorable: bool,
    pub(crate) closeable: bool,
    pub(crate) ungroupable: bool,
    pub(crate) draggable: bool,
    pub(crate) accepts_tab_drop: bool,
}

/// Root-level capabilities for generic tab-strip commands without target data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TabStripSurfaceCapabilities {
    pub(crate) previous_available: bool,
    pub(crate) next_available: bool,
    pub(crate) overflow_available: bool,
    pub(crate) restore_available: bool,
    pub(crate) create_group_available: bool,
    pub(crate) tab_drop_at_end_available: bool,
}
