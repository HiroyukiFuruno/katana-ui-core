#[path = "tab_strip_projection_lease/types.rs"]
mod model;

pub use model::{
    TabStripContextMenuPresentation, TabStripControlPresentation, TabStripCorrelation,
    TabStripDropPolicy, TabStripGroupCapabilities, TabStripGroupColorPresentation,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripMenuEntry, TabStripMenuOperation, TabStripNavigationPresentation, TabStripProjection,
    TabStripProjectionLease, TabStripRenamePolicy, TabStripRootItem, TabStripScrollPresentation,
    TabStripSurfaceCapabilities, TabStripSwatchDescriptor, TabStripSwatchTarget,
    TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget, TabStripText,
};

#[cfg(test)]
mod tests;
