use crate::render_model::{UiRect, UiStateId};

mod types;

use types::ActivePointer;

pub use types::*;

#[cfg(test)]
#[path = "gesture/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "gesture_coverage_tests.rs"]
mod coverage_tests;

#[path = "gesture/smooth_scroll.rs"]
mod smooth_scroll;
use smooth_scroll::{contains, handled};

#[path = "gesture/apply_pointer_override.rs"]
mod apply_pointer_override;
