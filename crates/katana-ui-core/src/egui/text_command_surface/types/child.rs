#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EguiTextCommandSurfaceChild {
    SelectionDialog,
    TabStrip,
    TabStripOverlay,
    SourceAddress,
    Text,
    Preview,
    Toolbar,
    Search,
    Floating,
    ContextMenu,
    StatusBar,
    DiagnosticsList,
}
