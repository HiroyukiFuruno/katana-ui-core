import re


class CompositorChecks:
    def artifact_compositor_boundary_failures(self) -> list[str]:
        adapter_root = self.root / "crates/katana-ui-core/src/egui"
        public_entry = adapter_root / "artifact_compositor.rs"
        if not public_entry.exists():
            return []
        source = self.read(public_entry)
        required_entry_tokens = (
            "pub struct ArtifactCompositor",
            "impl ArtifactCompositor",
            "pub fn compose",
            "artifact_compositor_types",
            "artifact_compositor_paint",
        )
        failures = [
            f"{self.relative(public_entry)}: public artifact compositor missing `{token}`"
            for token in required_entry_tokens
            if token not in source
        ]
        if re.search(r"^pub\s+fn\s+compose_artifact_plans", source, re.MULTILINE):
            failures.append(
                f"{self.relative(public_entry)}: public free compositor function is forbidden"
            )

        storybook_root = self.root / "crates/katana-ui-core-storybook/src/visual"
        callers = (
            storybook_root / "text_surface_artifact.rs",
            storybook_root / "command_chrome_artifact.rs",
            storybook_root / "command_chrome_artifact_writer_composite.rs",
        )
        for caller in callers:
            if not caller.exists():
                continue
            caller_source = self.read(caller)
            if "ArtifactCompositor::compose" not in caller_source:
                failures.append(
                    f"{self.relative(caller)}: Storybook must call `ArtifactCompositor::compose`"
                )
            for token in (
                "blend_at(",
                "blend_fill(",
                "blend_texture(",
                "fn source_over(",
                "fn nearest_texture_pixel(",
                "fn validate_texture(",
                "overlay_plan_into(",
                "pixel_index(",
                "composite_canvas_dimensions(",
                "translate_rect(",
                "union_bounds(",
                "include_bounds(",
                "StorybookFallbackRenderer",
                "minifb",
                "fontdue",
                "fontdb",
            ):
                if token in caller_source:
                    failures.append(
                        f"{self.relative(caller)}: private compositor/fallback token `{token}` is forbidden"
                    )

        compositor_sources = self.rust_files(adapter_root)
        manual_tokens = ("fn source_over(", "fn nearest_texture_pixel(", "fn validate_texture(")
        for path in compositor_sources:
            source = path.read_text(encoding="utf-8")
            if path in (
                adapter_root / "artifact_compositor_blend.rs",
                adapter_root / "artifact_compositor_blend/fill_texture.rs",
            ):
                continue
            for token in manual_tokens:
                if token in source:
                    failures.append(
                        f"{self.relative(path)}: manual compositor token `{token}` belongs only to KUC artifact compositor"
                    )
        return failures

    def egui_command_chrome_adapter_boundary_failures(self) -> list[str]:
        source_root = self.root / "crates/katana-ui-core/src/egui"
        paths = tuple(sorted(source_root.glob("command_chrome*.rs")))
        if not paths:
            return []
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
            "load_system_fonts",
            "SystemSource",
            "/System/Library/Fonts",
            "/Library/Fonts",
            "/usr/share/fonts",
            "C:\\\\Windows\\\\Fonts",
            "cosmic_text::",
            "painter().text(",
            "painter.text(",
            "draw_glyph",
            "rasterize_glyph",
            "UiIconProps::new(",
            "katana_language_editor",
            "katana_document_viewer",
            "KatanA",
            "KLE",
            "KDV",
            "Markdown",
            'replace("⭐',
            "replace('⭐",
        )
        failures: list[str] = []
        for path in paths:
            source = self.read(path)
            failures.extend(
                f"{self.relative(path)}: command chrome adapter must not contain `{token}`"
                for token in forbidden_tokens
                if token in source
            )
        return failures
