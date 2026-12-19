from __future__ import annotations
from pathlib import Path
from storybook_ui_harness_sources import StorybookUiHarnessSources
from .button_family_interaction_contract_failures import ButtonFamilyInteractionContractFailuresMethods
from .closeable_tab_strip_context_menu_contract_failures import (
    CloseableTabStripContextMenuContractFailuresMethods,
)
from .failures import FailuresMethods
from .inspector_option_contract_failures import InspectorOptionContractFailuresMethods
from .panel_instance_interaction_contract_failures import PanelInstanceInteractionContractFailuresMethods
from .preset_tab_scroll_clip_hit_contract_failures import PresetTabScrollClipHitContractFailuresMethods
from .required_inspector_option_contract_tokens import RequiredInspectorOptionContractTokensMethods
from .required_option_semantic_tokens import RequiredOptionSemanticTokensMethods
from .selection_list_preset_instance_contract_failures import SelectionListPresetInstanceContractFailuresMethods
from .settings_list_instance_interaction_contract_failures import (
    SettingsListInstanceInteractionContractFailuresMethods,
)
from .toggle_instance_interaction_contract_failures import ToggleInstanceInteractionContractFailuresMethods


class StorybookUiInteractionHarness(
    FailuresMethods,
    InspectorOptionContractFailuresMethods,
    PresetTabScrollClipHitContractFailuresMethods,
    ButtonFamilyInteractionContractFailuresMethods,
    SelectionListPresetInstanceContractFailuresMethods,
    SettingsListInstanceInteractionContractFailuresMethods,
    CloseableTabStripContextMenuContractFailuresMethods,
    ToggleInstanceInteractionContractFailuresMethods,
    PanelInstanceInteractionContractFailuresMethods,
    RequiredOptionSemanticTokensMethods,
    RequiredInspectorOptionContractTokensMethods,
):
    def __init__(self, root: Path) -> None:
        self.root = root
        self.sources = StorybookUiHarnessSources(root)
