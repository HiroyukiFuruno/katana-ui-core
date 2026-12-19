from __future__ import annotations
from guardrails.rust_source import read_module
from .context import (
    DEDICATED_PAGE_ARM,
    LABEL_TOKEN,
    LEAF_CHANGE_ROW,
    LEAF_CHANGE_STATUS_ROW,
    OPTION_ARM,
    OPTION_ARRAY,
    PAGE_LIST_BLOCK,
    PAGE_TOKEN,
    PRESET_ARM,
    PRIORITY_ROW,
    SPLIT_SUMMARY_COUNT,
    STORY_PATH_PAGE,
)


class RequiredPagesMethods:
    def required_pages(self) -> list[str]:
        return self.page_list("CANVAS_REQUIRED_PAGES", "REQUIRED_PAGES")

    def interactive_runtime_pages(self) -> list[str]:
        return self.page_list("INTERACTIVE_RUNTIME_PAGES")

    def page_list(self, *names: str) -> list[str]:
        source = self.read("crates/katana-ui-core-storybook/src/requirements.rs")
        blocks = {
            match.group("name"): PAGE_TOKEN.findall(match.group("body"))
            for match in PAGE_LIST_BLOCK.finditer(source)
        }
        for name in names:
            if name in blocks:
                return blocks[name]
        return []

    def preset_counts(self) -> dict[str, int]:
        counts: dict[str, int] = {}
        for source in self.preset_sources():
            for arm in PRESET_ARM.finditer(source):
                labels = LABEL_TOKEN.findall(arm.group(2))
                for page in PAGE_TOKEN.findall(arm.group(1)):
                    counts[page] = len(labels)
        return counts

    def preset_sources(self) -> list[str]:
        return self.reachable_sources(
            "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs"
        )

    def menu_pages(self) -> list[str]:
        pages: list[str] = []
        catalog = self.root / "crates/katana-ui-core-storybook/src/catalog"
        for path in sorted(catalog.glob("story_paths_*.rs")):
            pages.extend(STORY_PATH_PAGE.findall(read_module(path)))
        return pages

    def leaf_changes(self) -> dict[str, str]:
        path = (
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-menu-change-split.md"
        )
        if not path.exists():
            return {}
        return {
            page: change
            for page, change in LEAF_CHANGE_ROW.findall(read_module(path))
        }

    def leaf_statuses(self) -> dict[str, str]:
        path = (
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-menu-change-split.md"
        )
        if not path.exists():
            return {}
        return {
            page: status.strip()
            for page, _change, status in LEAF_CHANGE_STATUS_ROW.findall(
                read_module(path)
            )
        }

    def split_summary_counts(self) -> dict[str, int]:
        path = (
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-menu-change-split.md"
        )
        if not path.exists():
            return {}
        return {
            label: int(count)
            for label, count in SPLIT_SUMMARY_COUNT.findall(read_module(path))
        }

    def dedicated_pages(self) -> set[str]:
        pages: set[str] = set()
        for source in self.reachable_sources(
            "crates/katana-ui-core-storybook/src/visual/dedicated.rs", max_depth=1
        ):
            for arm in DEDICATED_PAGE_ARM.finditer(source):
                pages.update(PAGE_TOKEN.findall(arm.group(1)))
        return pages

    def priority_order(self) -> list[tuple[str, str, str]]:
        path = (
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-menu-priority-order.md"
        )
        if not path.exists():
            return []
        return PRIORITY_ROW.findall(read_module(path))

    def option_pages(self) -> dict[str, str]:
        source = self.read(
            "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs"
        )
        pages: dict[str, str] = {}
        for arm in OPTION_ARM.finditer(source):
            target = arm.group(2) or arm.group(3)
            for page in PAGE_TOKEN.findall(arm.group(1)):
                pages[page] = target
        return pages

    def option_counts(self) -> dict[str, int]:
        counts: dict[str, int] = {}
        for source in self.option_sources():
            counts.update(
                {
                    name: body.count("StorybookUiOptionContract::new(")
                    for name, body in OPTION_ARRAY.findall(source)
                }
            )
        return counts

    def option_settings_by_page(self) -> dict[str, set[str]]:
        options_by_array = self.option_settings_by_array()
        return {
            page: options_by_array.get(array_name, set())
            for page, array_name in self.option_pages().items()
        }
