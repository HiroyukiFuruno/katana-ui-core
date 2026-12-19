use super::{EXTENSIONS_SIDE_MENU_INDEX, SideMenuScreenState};

impl SideMenuScreenState {
    pub(super) fn state_label(&self) -> &'static str {
        match (self.selected_index, self.focus_index) {
            (Some(0), Some(0)) => "route=0 focus=0",
            (Some(1), Some(1)) => "route=1 focus=1",
            (Some(2), Some(2)) => "route=2 focus=2",
            (Some(EXTENSIONS_SIDE_MENU_INDEX), Some(EXTENSIONS_SIDE_MENU_INDEX)) => {
                "route=3 focus=3"
            }
            (Some(_), Some(_)) => "route=4 focus=4",
            (None, Some(0)) => "route=none focus=0",
            (None, Some(1)) => "route=none focus=1",
            (None, Some(2)) => "route=none focus=2",
            (None, Some(EXTENSIONS_SIDE_MENU_INDEX)) => "route=none focus=3",
            (None, Some(_)) => "route=none focus=4",
            (Some(0), None) => "route=0 focus=none",
            (Some(1), None) => "route=1 focus=none",
            (Some(2), None) => "route=2 focus=none",
            (Some(EXTENSIONS_SIDE_MENU_INDEX), None) => "route=3 focus=none",
            (Some(_), None) => "route=4 focus=none",
            (None, None) => "route=none focus=none",
        }
    }
}
