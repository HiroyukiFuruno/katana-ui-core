use super::actions::apply_disclosure_action;

use super::modal_render::native_modal_props;

use super::popover_render::popover_props;

use super::types::DisclosureTypedModel;

use crate::component::ComponentAction;

use crate::interaction::{UiAction, UiActionResult};

use crate::molecule::DisclosureTriggerArea;

use crate::molecule::state::MoleculeState;

use crate::render_model::{
    UiDisclosureIndicatorPosition, UiDisclosureProps, UiDisclosureTriggerArea, UiInteractivePreset,
    UiNode, UiNodeKind, UiStateId,
};

use serde::{Deserialize, Serialize};

#[macro_use]
#[path = "disclosure_molecule_macro.rs"]
mod disclosure_molecule_macro;

disclosure_molecule!(Accordion, UiNodeKind::Accordion);

disclosure_molecule!(Modal, UiNodeKind::Modal);

disclosure_molecule!(Popover, UiNodeKind::Popover);

disclosure_molecule!(Tooltip, UiNodeKind::Tooltip);

disclosure_molecule!(NotificationToast, UiNodeKind::NotificationToast);

disclosure_molecule!(SlideControl, UiNodeKind::SlideControl);

#[path = "model/props.rs"]
mod props;
use props::{disclosure_props, modal_props, render_popover_props};
