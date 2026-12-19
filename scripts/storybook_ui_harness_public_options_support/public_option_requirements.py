from __future__ import annotations
from .all import AllMethods
from .for_pages import ForPagesMethods
from .text_input import TextInputMethods


class PublicOptionRequirements(
    AllMethods,
    TextInputMethods,
    ForPagesMethods,
):
    ACTION_BUILDERS_SOURCE = "crates/katana-ui-core/src/interaction/action_builders.rs"
    ATOM_SOURCE = "crates/katana-ui-core/src/atom/mod.rs"
    ATOM_OPTIONS_SOURCE = "crates/katana-ui-core/src/atom/options.rs"
    COMMON_PROPS_SOURCE = "crates/katana-ui-core/src/render_model/common.rs"
    INPUT_SOURCE = "crates/katana-ui-core/src/atom/typed.rs"
    TEXT_AREA_BUILDER_SOURCE = "crates/katana-ui-core/src/atom/text_area/builders.rs"
    TEXT_AREA_SOURCE = "crates/katana-ui-core/src/atom/text_area/options.rs"
    SELECTION_CHOICE_SOURCE = "crates/katana-ui-core/src/molecule/selection/choice.rs"
    SELECTION_SOURCE = "crates/katana-ui-core/src/molecule/selection/options.rs"
    TABS_SOURCE = "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/options.rs"
    TABS_ACTION_SOURCE = (
        "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/actions.rs"
    )
    TABS_SCROLL_SOURCE = (
        "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/scroll.rs"
    )
