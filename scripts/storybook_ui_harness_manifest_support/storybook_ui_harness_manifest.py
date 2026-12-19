from __future__ import annotations
from pathlib import Path
from .failures import FailuresMethods
from .manual_pending_acceptance_contract_failures import ManualPendingAcceptanceContractFailuresMethods


class StorybookUiHarnessManifest(
    FailuresMethods,
    ManualPendingAcceptanceContractFailuresMethods,
):
    def __init__(self, root: Path, required_pages: list[str]) -> None:
        self.root = root
        self.required_pages = required_pages
