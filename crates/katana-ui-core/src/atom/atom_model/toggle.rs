use super::{Toggle, UiHoverTarget};

impl Toggle {
    #[must_use]
    pub fn hover_target(&self, hovered: bool) -> UiHoverTarget {
        UiHoverTarget::new(self.state_id().clone(), hovered)
    }
}
