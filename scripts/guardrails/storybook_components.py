import re
import tomllib


class StorybookComponentsChecks:
    def storybook_live_component_contract_failures(self) -> list[str]:
        failures: list[str] = []
        storybook_src = self.root / "crates/katana-ui-core-storybook/src"
        forbidden_tokens = (
            "KatanaSvgIcon",
            "katana_icons",
            "katana_svg_icons",
            "katana-icons",
        )
        for path in self.rust_files(storybook_src):
            source = self.read(path)
            for token in forbidden_tokens:
                if token in source:
                    failures.append(
                        f"{self.relative(path)}: Storybook must pass generic props into live KUC components; forbidden token `{token}`"
                    )

        asset_dir = self.root / "crates/katana-ui-core-storybook/assets/katana-icons"
        if asset_dir.exists() and any(asset_dir.rglob("*.svg")):
            failures.append(
                "crates/katana-ui-core-storybook/assets/katana-icons: Storybook fixtures must not create a Katana-namespaced icon pack"
            )
        failures.extend(self.storybook_tabs_core_bridge_failures(storybook_src))
        failures.extend(self.storybook_tabs_layout_order_failures(storybook_src))
        failures.extend(
            self.storybook_closeable_tab_strip_core_bridge_failures(storybook_src)
        )
        failures.extend(self.storybook_input_core_bridge_failures(storybook_src))
        failures.extend(self.storybook_search_core_bridge_failures(storybook_src))
        failures.extend(self.storybook_selection_core_bridge_failures(storybook_src))

        docs = self.generic_contract_docs_source()
        required_doc_tokens = (
            "Storybook は絵ではない",
            "KUC の実部品",
            "props / state / event / action / callback",
            "replay surface",
        )
        failures.extend(
            f"storybook live component contract docs missing token: {token}"
            for token in required_doc_tokens
            if token not in docs
        )
        return failures

    def storybook_svg_runtime_boundary_failures(self) -> list[str]:
        storybook_root = self.root / "crates/katana-ui-core-storybook"
        cargo_toml = storybook_root / "Cargo.toml"
        icon_raster = storybook_root / "src/visual/ui_tree_canvas_svg_icon.rs"
        if not cargo_toml.exists() and not icon_raster.exists():
            return []

        failures: list[str] = []
        if not cargo_toml.exists():
            failures.append(
                "crates/katana-ui-core-storybook/Cargo.toml: Storybook SVG runtime dependency file is missing"
            )
        else:
            manifest = tomllib.loads(self.read(cargo_toml))
            core_dependency = manifest.get("dependencies", {}).get("katana-ui-core")
            if not (
                isinstance(core_dependency, dict)
                and core_dependency.get("workspace") is True
                and "storybook-artifacts" in core_dependency.get("features", [])
            ):
                failures.append(
                    "crates/katana-ui-core-storybook/Cargo.toml: Storybook must depend on katana-ui-core with the storybook-artifacts feature"
                )
            cargo_source = self.read(cargo_toml)
            for dependency in ("resvg", "tiny-skia"):
                if re.search(rf"(?m)^\s*{re.escape(dependency)}(?:\.|\s|=)", cargo_source):
                    failures.append(
                        "crates/katana-ui-core-storybook/Cargo.toml: "
                        f"Storybook must not directly depend on private SVG raster dependency `{dependency}`"
                    )

        if not icon_raster.exists():
            failures.append(
                "crates/katana-ui-core-storybook/src/visual/ui_tree_canvas_svg_icon.rs: Storybook SVG runtime adapter is missing"
            )
            return failures

        source = self.read(icon_raster)
        required_tokens = (
            "katana_ui_core::svg_raster",
            "UiSvgRasterRequest",
            "UiSvgRasterizer",
            "rasterize(&request)",
        )
        failures.extend(
            f"{self.relative(icon_raster)}: Storybook SVG runtime adapter missing token `{token}`"
            for token in required_tokens
            if token not in source
        )
        forbidden_tokens = (
            "resvg::",
            "tiny_skia::",
            "usvg::",
            "Pixmap",
            "Tree::from_str",
            "fn apply_paint_policy",
            "fn unpremultiply",
            "HashMap<",
            "VecDeque<",
        )
        failures.extend(
            f"{self.relative(icon_raster)}: Storybook must not retain a private SVG raster path `{token}`"
            for token in forbidden_tokens
            if token in source
        )
        return failures

    def command_chrome_boundary_failures(self) -> list[str]:
        command_chrome = self.root / "crates/katana-ui-core/src/molecule/command_chrome"
        if not command_chrome.exists():
            return []

        failures: list[str] = []
        forbidden_tokens = (
            "KatanA",
            "KLE",
            "KDV",
            "Markdown",
            "katana_language_editor",
            "egui::",
            "TextEdit",
            "FontDefinitions",
            "load_system_fonts",
            "UiIconProps::new(",
            '"Match case"',
            '"Whole word"',
            '"Use regex"',
            '"Previous result"',
            '"Next result"',
            '"Replace all"',
            '"Search controls"',
        )
        for path in self.rust_files(command_chrome):
            source = self.read(path)
            failures.extend(
                f"{self.relative(path)}: command chrome must not contain forbidden token `{token}`"
                for token in forbidden_tokens
                if token in source
            )
        return failures
