from __future__ import annotations
from pathlib import Path
from .option_settings_by_array import OptionSettingsByArrayMethods
from .required_pages import RequiredPagesMethods


class StorybookUiHarnessSources(
    RequiredPagesMethods,
    OptionSettingsByArrayMethods,
):
    def __init__(self, root: Path) -> None:
        self.root = root
