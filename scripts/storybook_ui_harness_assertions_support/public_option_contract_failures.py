from __future__ import annotations
from guardrails.rust_source import read_module
from storybook_ui_harness_public_options import PublicOptionRequirements


class PublicOptionContractFailuresMethods:
    def public_option_contract_failures(self) -> list[str]:
        settings_by_page = self.sources.option_settings_by_page()
        failures: list[str] = []
        for requirement in PublicOptionRequirements.all():
            source = self.read_optional(requirement.source)
            if requirement.source_token not in source:
                continue
            settings = settings_by_page.get(requirement.page, set())
            if requirement.setting not in settings:
                failures.append(
                    f"{requirement.page}: public option `{requirement.source_token}` "
                    f"missing Storybook Inspector option `{requirement.setting}`"
                )
        return failures

    def read_optional(self, relative: str) -> str:
        path = self.root / relative
        if not path.exists():
            return ""
        return read_module(path)
