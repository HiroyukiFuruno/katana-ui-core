from __future__ import annotations
from pathlib import Path
from guardrails.rust_source import read_module
from .context import MODULE_DECLARATION, MODULE_REFERENCE, OPTION_ARRAY, OPTION_SETTING


class OptionSettingsByArrayMethods:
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
            # Rust のテストランナーは宣言された子の #[test] を直接実行する。
            for candidate in declarations.values():
                if candidate.is_file() and "#[test]" in candidate.read_text(encoding="utf-8"):
                    pending.append((candidate, depth + 1))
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
        return read_module((self.root / relative))
