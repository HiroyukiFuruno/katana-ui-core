import re


class TextArtifactsChecks:
    def egui_text_surface_adapter_boundary_failures(self) -> list[str]:
        core_root = self.root / "crates/katana-ui-core"
        source_root = core_root / "src/egui/text_surface"
        if not core_root.exists() and not source_root.exists():
            return []

        failures: list[str] = []
        manifest = core_root / "Cargo.toml"
        if not manifest.exists():
            return [
                "crates/katana-ui-core/Cargo.toml: shared egui adapter manifest is missing"
            ]
        manifest_source = self.read(manifest)
        forbidden_dependencies = (
            "katana-language-editor",
            "katana-document-viewer",
            "katana-render-runtime",
        )
        failures.extend(
            "crates/katana-ui-core/Cargo.toml: "
            f"shared egui module must not directly depend on `{dependency}`"
            for dependency in forbidden_dependencies
            if re.search(rf"(?m)^\s*{re.escape(dependency)}(?:\.|\s|=)", manifest_source)
        )

        forbidden_tokens = (
            "egui::TextEdit",
            "TextEdit::",
            "egui::Popup",
            "Popup::",
            "MenuButton",
            "menu_button(",
            "egui::Label",
            "Label::",
            "ui.label(",
            "ui.button(",
            "FontDefinitions",
            "FontData",
            "FontFamily::Name",
            "load_system_fonts",
            "SystemSource",
            "/System/Library/Fonts",
            "/Library/Fonts",
            "/usr/share/fonts",
            "C:\\\\Windows\\\\Fonts",
            "cosmic_text::",
            "resvg::",
            "tiny_skia::",
            "painter().text(",
            "painter.text(",
            "draw_glyph",
            "rasterize_glyph",
            "GlyphAtlas",
            "UiIconProps::new(",
            "katana_language_editor",
            "katana_document_viewer",
            "KatanA",
            "KLE",
            "KDV",
            "Markdown",
            'replace("⭐',
            "replace('⭐",
            "replace(\"☆",
            "replace('☆",
        )
        for path in self.rust_files(source_root):
            source = self.read(path)
            failures.extend(
                f"{self.relative(path)}: shared text surface adapter must not contain `{token}`"
                for token in forbidden_tokens
                if token in source
            )
        return failures

    def text_surface_storybook_artifact_boundary_failures(self) -> list[str]:
        storybook_root = self.root / "crates/katana-ui-core-storybook/src/visual"
        runtime = storybook_root / "text_surface_runtime.rs"
        artifact = storybook_root / "text_surface_artifact.rs"
        if not runtime.exists() and not artifact.exists():
            return []
        if not runtime.exists() or not artifact.exists():
            missing = runtime if not runtime.exists() else artifact
            return [
                f"{self.relative(missing)}: TextSurface Storybook artifact path is incomplete"
            ]

        sources = tuple(sorted(storybook_root.glob("text_surface*.rs")))
        source_by_path = {path: self.read(path) for path in sources}
        combined = "\n".join(source_by_path.values())
        required_runtime_tokens = (
            "EguiTextSurfaceAdapter",
            "egui::RawInput",
            "run_scripted_sequence",
            "TextSurfaceArtifactFrame",
            "TextSurfaceEvent",
            "actual_egui_script_is_deterministic_and_covers_editor_surface_events",
            "scripted_artifact_writes_plan_only_png_gif_and_manifest",
        )
        required_artifact_tokens = (
            "TextSurfacePaintOperationKind",
            "render_artifact_frame",
            "write_png",
            "write_gif",
            "adapter-paint-plan-only",
            "actual-egui-raw-input",
            "color_emoji_texture_present",
            "star_variation_selector_present",
        )
        failures = [
            f"{self.relative(runtime)}: TextSurface Storybook actual-egui contract missing `{token}`"
            for token in required_runtime_tokens
            if token not in combined
        ]
        failures.extend(
            f"{self.relative(artifact)}: TextSurface Storybook artifact contract missing `{token}`"
            for token in required_artifact_tokens
            if token not in combined
        )
        if not re.search(r"adapter\s*\.show\(\s*ui,\s*surface", combined):
            failures.append(
                f"{self.relative(runtime)}: TextSurface Storybook actual-egui contract missing `adapter.show(ui, surface`"
            )

        forbidden_runtime_tokens = (
            "egui::Canvas",
            "TextRenderer",
            "render_storybook_canvas",
            "TextSurfaceAction::",
            "surface.apply_action(",
            "layout_for_surface",
            "rasterize_surface",
            "painter.text(",
            "painter().text(",
            "draw_glyph",
            "rasterize_glyph",
            "GlyphAtlas",
            "shape_count",
            "shapes.len()",
            "replace(\"⭐",
            "replace('⭐",
            "replace(\"☆",
            "replace('☆",
        )
        for path, source in source_by_path.items():
            failures.extend(
                f"{self.relative(path)}: TextSurface Storybook must not contain `{token}`"
                for token in forbidden_runtime_tokens
                if token in source
            )
        return failures
