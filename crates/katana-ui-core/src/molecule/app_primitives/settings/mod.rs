mod activation;

mod component_action;

mod hit_test;

mod host_action;

mod layout_metrics;

mod list_types;

mod query;

mod render;

mod state;

mod types;

use crate::render_model::{UiCursor, UiNode, UiNodeId, UiNodeKind, UiStateId};

use std::collections::BTreeSet;

pub use hit_test::{
    SettingsListHitRect, SettingsListHitTarget, SettingsListHitTestInput,
    SettingsListHitTestResult, SettingsListInteraction,
};

pub use layout_metrics::SettingsListLayoutMetrics;

pub use list_types::SettingsList;

pub use query::SettingsVisibleSection;

pub use types::{
    SettingsControl, SettingsControlKind, SettingsControlOption, SettingsDirtyVisualization,
    SettingsField, SettingsKeyboardInput, SettingsListAction, SettingsListDensity,
    SettingsListEvent, SettingsSection, SettingsValue,
};

#[cfg(test)]
#[path = "action_contract_tests.rs"]
mod action_contract_tests;

#[cfg(test)]
#[path = "hit_contract_tests.rs"]
mod hit_contract_tests;

#[cfg(test)]
#[path = "hover_contract_tests.rs"]
mod hover_contract_tests;

#[cfg(test)]
#[path = "render_tests.rs"]
mod render_tests;

#[cfg(test)]
#[path = "target_contract_tests.rs"]
mod target_contract_tests;

#[path = "settings_model/field_id_action.rs"]
mod field_id_action;

#[path = "settings_model/hit_section_id.rs"]
mod hit_section_id;
