import re


class GridRenderingChecks:
    def generic_grid_boundary_failures(self) -> list[str]:
        grid_dir = self.root / "crates/katana-ui-core/src/molecule/generic_grid"
        grid_props = self.root / "crates/katana-ui-core/src/render_model/typed_grid.rs"
        grid_prop_types = (
            self.root / "crates/katana-ui-core/src/render_model/typed_grid_types.rs"
        )
        change = self.root / "openspec/changes/v0-2-0-generic-2d-grid"
        if not grid_dir.exists() and not grid_props.exists() and not change.exists():
            return []

        failures: list[str] = []
        required = (
            grid_dir / "mod.rs",
            grid_dir / "axis.rs",
            grid_dir / "axis_types.rs",
            grid_dir / "component.rs",
            grid_dir / "component_types.rs",
            grid_dir / "geometry.rs",
            grid_dir / "selection.rs",
            grid_props,
            grid_prop_types,
            self.root / "crates/katana-ui-core/tests/generic_grid_axis_contract.rs",
            self.root / "crates/katana-ui-core/tests/generic_grid_component_contract.rs",
            self.root / "examples/kuc-consumer-app/tests/generic_public_contract.rs",
        )
        for path in required:
            if not path.exists():
                failures.append(f"{self.relative(path)}: generic grid contract file is missing")

        forbidden_tokens = (
            "xlsx",
            "docx",
            "pptx",
            "spreadsheet",
            "formula",
            "pivot",
            "katana-document-viewer",
            "katana_document_viewer",
            "egui",
            "gpui",
            "iced",
            "tauri",
            "winit",
            "gtk",
        )
        sources = [
            *self.rust_files(grid_dir),
            *([grid_props] if grid_props.exists() else []),
            *([grid_prop_types] if grid_prop_types.exists() else []),
        ]
        for path in sources:
            source = self.read(path).lower()
            for token in forbidden_tokens:
                if token in source:
                    failures.append(
                        f"{self.relative(path)}: generic grid contains forbidden format or framework token `{token}`"
                    )

        dependency_files = (self.root / "crates/katana-ui-core/Cargo.toml",)
        dependency_forbidden_tokens = tuple(
            token for token in forbidden_tokens if token != "egui"
        )
        for path in dependency_files:
            if not path.exists():
                continue
            source = self.read(path).lower()
            for token in dependency_forbidden_tokens:
                if re.search(rf"(?m)^\s*{re.escape(token)}\s*=", source):
                    failures.append(
                        f"{self.relative(path)}: generic grid must not add dependency `{token}`"
                    )
        return failures

    def adapter_svg_render_plan_failures(self) -> list[str]:
        core_plan = self.root / "crates/katana-ui-core/src/render_model/svg_icon_render_plan.rs"
        core_pixel_plan = self.root / "crates/katana-ui-core/src/render_model/svg_icon_pixel_plan.rs"
        render_model_mod = self.root / "crates/katana-ui-core/src/render_model/mod.rs"
        core_test = self.root / "crates/katana-ui-core/tests/svg_icon_render_plan_contract.rs"
        required_sources = (
            (
                core_plan,
                (
                    "pub struct UiSvgIconRenderPlan",
                    "pub svg_source: String",
                    "pub view_box: String",
                    "pub path_summary: String",
                    "pub paint_policy: super::UiSvgPaintPolicy",
                    "pub theme_token: String",
                    "pub callback: String",
                    "pub fn collect_from_tree",
                    "leading_slot",
                    "trailing_icon_buttons",
                ),
            ),
            (
                core_pixel_plan,
                (
                    "pub struct UiSvgIconPixelPlan",
                    "pub struct UiSvgIconViewBox",
                    "pub viewport: UiRect",
                    "pub scale_x_milli: u32",
                    "pub scale_y_milli: u32",
                    "pub pixel_ready: bool",
                    "UiSvgIconRenderPlan::collect_from_tree",
                    "DEFAULT_SVG_ICON_BOX_PX",
                ),
            ),
            (
                render_model_mod,
                (
                    "pub use svg_icon_pixel_plan",
                    "UiSvgIconPixelPlan",
                    "UiSvgIconViewBox",
                    "pub use svg_icon_render_plan::UiSvgIconRenderPlan",
                ),
            ),
            (
                core_test,
                (
                    "CALLER_SEARCH_SVG",
                    "CALLER_CLEAR_SVG",
                    "UiSvgIconRenderPlan::collect_from_tree",
                    "UiSvgIconPixelPlan::collect_from_tree",
                    "svg_icon_pixel_plan_preserves_viewbox_scale_and_paint_contract",
                    "semantic_fingerprint_changes_when_text_entry_svg_or_callback_changes",
                    "svg_icon_render_plan_preserves_external_svg_metadata_for_adapters",
                    "UiSvgPaintPolicy::StrokeOnly",
                ),
            ),
        )
        failures: list[str] = []
        for path, tokens in required_sources:
            if not path.exists():
                failures.append(f"{self.relative(path)}: SVG icon render plan contract file is missing")
                continue
            source = self.read(path)
            failures.extend(
                f"{self.relative(path)}: SVG icon render plan contract missing token: {token}"
                for token in tokens
                if token not in source
            )

        return failures
