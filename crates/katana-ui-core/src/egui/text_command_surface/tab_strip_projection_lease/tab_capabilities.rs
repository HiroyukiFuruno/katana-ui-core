use super::TabStripTabCapabilities;

impl TabStripTabCapabilities {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            active: false,
            dirty: false,
            pinned: false,
            selectable: false,
            closeable: false,
            draggable: false,
            accepts_tab_drop: false,
            groupable: false,
            virtual_tab: false,
        }
    }
    #[must_use]
    pub const fn active(mut self, value: bool) -> Self {
        self.active = value;
        self
    }

    #[must_use]
    pub const fn dirty(mut self, value: bool) -> Self {
        self.dirty = value;
        self
    }

    #[must_use]
    pub const fn pinned(mut self, value: bool) -> Self {
        self.pinned = value;
        self
    }

    #[must_use]
    pub const fn selectable(mut self, value: bool) -> Self {
        self.selectable = value;
        self
    }

    #[must_use]
    pub const fn closeable(mut self, value: bool) -> Self {
        self.closeable = value;
        self
    }

    #[must_use]
    pub const fn draggable(mut self, value: bool) -> Self {
        self.draggable = value;
        self
    }

    #[must_use]
    pub const fn accepts_tab_drop(mut self, value: bool) -> Self {
        self.accepts_tab_drop = value;
        self
    }

    #[must_use]
    pub const fn groupable(mut self, value: bool) -> Self {
        self.groupable = value;
        self
    }

    #[must_use]
    pub const fn virtual_tab(mut self, value: bool) -> Self {
        self.virtual_tab = value;
        self
    }
}
