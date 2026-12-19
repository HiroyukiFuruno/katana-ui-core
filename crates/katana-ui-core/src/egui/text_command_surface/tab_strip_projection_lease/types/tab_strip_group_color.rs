use super::{RgbaColor, TabStripGroupColorPresentation};

impl TabStripGroupColorPresentation {
    #[must_use]
    pub const fn new(
        marker: RgbaColor,
        background: RgbaColor,
        collapsed_background: RgbaColor,
        member: RgbaColor,
    ) -> Self {
        Self {
            marker,
            background,
            collapsed_background,
            member,
        }
    }
}
