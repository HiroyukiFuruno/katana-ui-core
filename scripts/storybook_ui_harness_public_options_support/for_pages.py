from __future__ import annotations
from storybook_ui_harness_public_option_model import PublicOptionRequirement


class ForPagesMethods:
    @staticmethod
    def for_pages(
        pages: tuple[str, ...],
        mappings: tuple[tuple[str, str, str], ...],
    ) -> tuple[PublicOptionRequirement, ...]:
        return tuple(
            PublicOptionRequirement(page, source, token, setting)
            for page in pages
            for source, token, setting in mappings
        )

    @staticmethod
    def for_page(
        page: str,
        mappings: tuple[tuple[str, str, str], ...],
    ) -> tuple[PublicOptionRequirement, ...]:
        return tuple(
            PublicOptionRequirement(page, source, token, setting)
            for source, token, setting in mappings
        )
