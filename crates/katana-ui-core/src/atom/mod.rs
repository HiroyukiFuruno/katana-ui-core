mod action_policy;

pub mod chip;

mod defaults;

#[macro_use]
mod common_methods;

mod drag_handle;

mod drop_indicator;

mod image_surface;

mod input_boundary;

mod options;

pub mod shortcut_combo;

pub mod skeleton;

mod state;

mod state_actions;

#[cfg(test)]
mod tests;

pub mod text_area;

mod typed;

use crate::interaction::{UiAction, UiActionResult, UiHoverTarget};

use crate::render_model::{
    UiCommonProps, UiCursor, UiDimension, UiDisplay, UiHostActionSpec, UiNode, UiNodeKind,
    UiPointerEvents, UiPosition, UiProgressMode, UiSize, UiStateId, UiTone, UiVariant,
    UiVisualRole, UiZIndex,
};

use crate::state::{UiComponentState, UiStateHandle};

pub use chip::{Chip, ChipAction, ChipEvent, ChipKeyboardInput, ChipSize, ChipTone, ChipVariant};

pub use drag_handle::DragHandle;

pub use drop_indicator::DropIndicator;

pub use image_surface::ImageSurface;

pub use input_boundary::InputValidationError;

use serde::{Deserialize, Serialize};

pub use shortcut_combo::{
    KeyCombo, KeyKind, KeyModifiers, NamedKey, RuntimePlatform, ShortcutCombo, ShortcutPlatform,
    ShortcutPlatformProvider, ShortcutSeparator,
};

pub use skeleton::{Skeleton, SkeletonAnimation, SkeletonShape, SkeletonSize};

use state::AtomState;

pub use text_area::{
    TextArea, TextAreaAction, TextAreaActionOutcome, TextAreaCaretMove, TextAreaCompositionPhase,
    TextAreaCompositionState, TextAreaEvent, TextAreaKey, TextAreaKeyChord, TextAreaNewlineKey,
    TextAreaOptions, TextAreaResizeDelta, TextAreaResizeEvent, TextAreaSelection, TextAreaState,
    TextAreaSubmitKey, TextAreaTabBehavior, TextAreaValidationError, TextAreaWrapPolicy,
};

#[macro_use]
mod atom_model_macro;

atom_model!(Text, UiNodeKind::Text);

atom_model!(Icon, UiNodeKind::Icon);

atom_model!(Button, UiNodeKind::Button);

atom_model!(
    #[doc = "単一行の入力 atom。複数行入力、IME の複数行 preedit、自動行数調整は `TextArea` を使う。"]
    Input,
    UiNodeKind::Input
);

atom_model!(Checkbox, UiNodeKind::Checkbox);

atom_model!(Radio, UiNodeKind::Radio);

atom_model!(Badge, UiNodeKind::Badge);

atom_model!(Divider, UiNodeKind::Divider);

atom_model!(Spacer, UiNodeKind::Spacer);

atom_model!(KeyCap, UiNodeKind::KeyCap);

atom_model!(LoadingDots, UiNodeKind::LoadingDots);

atom_model!(Spinner, UiNodeKind::Spinner);

atom_model!(ProgressBar, UiNodeKind::ProgressBar);

atom_model!(ColorSwatch, UiNodeKind::ColorSwatch);

atom_model!(Toggle, UiNodeKind::Toggle);

atom_model!(SlideControl, UiNodeKind::SlideControl);

atom_model!(SvgButton, UiNodeKind::SvgButton);

atom_model!(TextButton, UiNodeKind::TextButton);

atom_model!(IconTextButton, UiNodeKind::IconTextButton);

#[path = "atom_model/toggle.rs"]
mod toggle;
