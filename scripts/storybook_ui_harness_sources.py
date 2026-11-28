from __future__ import annotations

import re
from pathlib import Path

PAGE_TOKEN = re.compile(r'"([a-z0-9-]+)"')
PAGE_LIST_BLOCK = re.compile(
    r"const\s+(?P<name>[A-Z_]+):\s*&\[\s*&str\s*\]\s*=\s*&\[(?P<body>.*?)\];",
    re.S,
)
LABEL_TOKEN = re.compile(r'"([^"]+)"')
STORY_PATH_PAGE = re.compile(r'page:\s*"([a-z0-9-]+)"')
LEAF_CHANGE_ROW = re.compile(
    r"\|\s*[^|]+\|\s*`([a-z0-9-]+)`\s*\|\s*`(storybook-page-[a-z0-9-]+)`\s*\|"
)
LEAF_CHANGE_STATUS_ROW = re.compile(
    r"\|\s*[^|]+\|\s*`([a-z0-9-]+)`\s*\|\s*`(storybook-page-[a-z0-9-]+)`\s*\|[^|]*\|\s*([^|]+)\|"
)
PRIORITY_ROW = re.compile(
    r"\|\s*(SB-\d{3})\s*\|\s*`([a-z0-9-]+)`\s*\|\s*`(storybook-page-[a-z0-9-]+)`\s*\|"
)
SPLIT_SUMMARY_COUNT = re.compile(r"`draw_page` page 別描画(あり|未作成):\s*(\d+)")
DEDICATED_PAGE_ARM = re.compile(r'((?:"[a-z0-9-]+"(?:\s*\|\s*)?)+)\s*=>\s*')
OPTION_ARM = re.compile(
    r'((?:"[a-z0-9-]+"(?:\s*\|\s*)?)+)\s*=>\s*(?:&([A-Z_]+)|\{\s*&([A-Z_]+)\s*\})',
    re.S,
)
PRESET_ARM = re.compile(
    r'((?:"[a-z0-9-]+"(?:\s*\|\s*)?)+)\s*=>\s*(?:Some\(\s*)?(?:\{\s*)?&\[(.*?)\]',
    re.S,
)
OPTION_ARRAY = re.compile(
    r"const\s+([A-Z_]+):\s+\[StorybookUiOptionContract;\s+\d+\]\s*=\s*\[(.*?)\];",
    re.S,
)
OPTION_SETTING = re.compile(r'StorybookUiOptionContract::new\(\s*"([^"]+)"')
MODULE_DECLARATION = re.compile(
    r'(?:#\[path\s*=\s*"(?P<path>[^"]+)"\]\s*)?mod\s+(?P<name>[A-Za-z_]\w*)\s*;',
    re.S,
)
MODULE_REFERENCE = re.compile(r'(?<![A-Za-z0-9_])(?:(?:super|self)::)?(?P<name>[A-Za-z_]\w*)::')


class StorybookUiHarnessSources:
    def __init__(self, root: Path) -> None:
        self.root = root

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
            pages.extend(STORY_PATH_PAGE.findall(path.read_text(encoding="utf-8")))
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
            for page, change in LEAF_CHANGE_ROW.findall(path.read_text(encoding="utf-8"))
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
                path.read_text(encoding="utf-8")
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
            for label, count in SPLIT_SUMMARY_COUNT.findall(path.read_text(encoding="utf-8"))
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
        return PRIORITY_ROW.findall(path.read_text(encoding="utf-8"))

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

    def option_settings_by_array(self) -> dict[str, set[str]]:
        settings: dict[str, set[str]] = {}
        for source in self.option_sources():
            settings.update(
                {
                    name: set(OPTION_SETTING.findall(body))
                    for name, body in OPTION_ARRAY.findall(source)
                }
            )
        return settings

    def option_sources(self) -> list[str]:
        return self.reachable_sources(
            "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs"
        )

    def reachable_sources(self, relative: str, max_depth: int | None = None) -> list[str]:
        """Read only Rust modules that an entry source actually references.

        The harness must follow ordinary module wiring after a source split, but
        it must not silently accept an uncalled helper merely because its file
        remains next to the entry module.
        """
        entry = self.root / relative
        if not entry.exists():
            return []
        pending: list[tuple[Path, int]] = [(entry, 0)]
        visited: set[Path] = set()
        sources: list[str] = []
        while pending:
            path, depth = pending.pop(0)
            if path in visited or not path.exists():
                continue
            visited.add(path)
            source = path.read_text(encoding="utf-8")
            sources.append(source)
            if max_depth is not None and depth >= max_depth:
                continue
            declarations = self.module_declarations(path, source)
            for name in {
                match.group("name") for match in MODULE_REFERENCE.finditer(source)
            }:
                candidate = declarations.get(name, path.parent / f"{name}.rs")
                if candidate.exists():
                    pending.append((candidate, depth + 1))
        return sources

    @staticmethod
    def module_declarations(path: Path, source: str) -> dict[str, Path]:
        declarations: dict[str, Path] = {}
        module_directory = path.parent if path.name == "mod.rs" else path.parent / path.stem
        for match in MODULE_DECLARATION.finditer(source):
            target = match.group("path")
            declarations[match.group("name")] = (
                path.parent / target if target is not None else module_directory / f"{match.group('name')}.rs"
            )
        return declarations

    def read(self, relative: str) -> str:
        return (self.root / relative).read_text(encoding="utf-8")
