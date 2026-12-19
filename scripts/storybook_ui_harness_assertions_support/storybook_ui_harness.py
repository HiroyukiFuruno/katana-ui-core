from __future__ import annotations
from pathlib import Path
from storybook_ui_harness_sources import StorybookUiHarnessSources
from .failures import FailuresMethods
from .leaf_change_failures import LeafChangeFailuresMethods
from .low_preset_counts import LowPresetCountsMethods
from .manual_acceptance_queue_failures import ManualAcceptanceQueueFailuresMethods
from .public_option_contract_failures import PublicOptionContractFailuresMethods
from .text_command_root_runtime_failures import TextCommandRootRuntimeFailuresMethods


class StorybookUiHarness(
    FailuresMethods,
    TextCommandRootRuntimeFailuresMethods,
    ManualAcceptanceQueueFailuresMethods,
    LeafChangeFailuresMethods,
    LowPresetCountsMethods,
    PublicOptionContractFailuresMethods,
):
    def __init__(self, root: Path) -> None:
        self.root = root
        self.sources = StorybookUiHarnessSources(root)
