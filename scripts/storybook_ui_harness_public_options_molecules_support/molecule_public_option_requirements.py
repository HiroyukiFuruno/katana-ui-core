from __future__ import annotations
from .all import AllMethods
from .shortcut_cheatsheet import ShortcutCheatsheetMethods


class MoleculePublicOptionRequirements(
    AllMethods,
    ShortcutCheatsheetMethods,
):
    DISCLOSURE_MODEL_SOURCE = "crates/katana-ui-core/src/molecule/disclosure/model.rs"
    DISCLOSURE_OPTIONS_SOURCE = "crates/katana-ui-core/src/molecule/disclosure/options.rs"
    DIAGNOSTICS_SOURCE = (
        "crates/katana-ui-core/src/molecule/structured/diagnostics_list/options.rs"
    )
    DIAGNOSTICS_ACTIONS_SOURCE = (
        "crates/katana-ui-core/src/molecule/structured/diagnostics_list/actions.rs"
    )
    DIAGNOSTICS_TYPES_SOURCE = (
        "crates/katana-ui-core/src/molecule/structured/diagnostics_list/types.rs"
    )
    DRAG_SOURCE_SOURCE = "crates/katana-ui-core/src/interaction/drag_and_drop/drag_source.rs"
    DROP_TARGET_SOURCE = "crates/katana-ui-core/src/interaction/drag_and_drop/drop_target.rs"
    EMPTY_STATE_SOURCE = "crates/katana-ui-core/src/molecule/empty_state/mod.rs"
    SHORTCUT_CHEATSHEET_SOURCE = "crates/katana-ui-core/src/molecule/shortcut_cheatsheet.rs"
    SETTINGS_LIST_SOURCE = "crates/katana-ui-core/src/molecule/app_primitives/settings/mod.rs"
    SETTINGS_CONTROL_SOURCE = (
        "crates/katana-ui-core/src/molecule/app_primitives/settings/control.rs"
    )
    SETTINGS_FIELD_SOURCE = "crates/katana-ui-core/src/molecule/app_primitives/settings/field.rs"
    SKELETON_CLUSTER_SOURCE = "crates/katana-ui-core/src/molecule/skeleton_cluster.rs"
    STATUS_BAR_SOURCE = "crates/katana-ui-core/src/molecule/status_bar.rs"
    STATUS_BAR_MODEL_SOURCE = "crates/katana-ui-core/src/molecule/status_bar_parts/model.rs"
    TOOLBAR_ACTION_SOURCE = "crates/katana-ui-core/src/molecule/toolbar/action_model.rs"
    TOOLBAR_GROUP_SOURCE = "crates/katana-ui-core/src/molecule/toolbar/group_model.rs"
    TOOLBAR_SOURCE = "crates/katana-ui-core/src/molecule/toolbar/options.rs"
    TOOLBAR_SPLIT_SOURCE = "crates/katana-ui-core/src/molecule/toolbar/split_model.rs"
    CONTEXT_MENU_SOURCE = (
        "crates/katana-ui-core/src/molecule/selection/context_menu/options.rs"
    )
    WINDOW_CONTROL_SOURCE = (
        "crates/katana-ui-core/src/molecule/selection/window_control_button_group/options.rs"
    )
