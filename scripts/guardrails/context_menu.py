import re


class ContextMenuChecks:
    def context_menu_adapter_boundary_failures(self) -> list[str]:
        adapter_root = self.root / "crates/katana-ui-core/src/egui/context_menu"
        types_path = adapter_root / "types.rs"
        adapter_path = adapter_root / "adapter.rs"
        compositor_types = self.root / "crates/katana-ui-core/src/egui/artifact_compositor_types.rs"
        compositor_paint = self.root / "crates/katana-ui-core/src/egui/artifact_compositor_paint.rs"
        storybook_root = self.root / "crates/katana-ui-core-storybook/src/visual"
        storybook_sources = tuple(sorted(storybook_root.glob("context_menu_surface*.rs")))
        if not adapter_root.exists() and not storybook_sources:
            return []
        failures: list[str] = []
        required_paths = (types_path, adapter_path, compositor_types, compositor_paint)
        failures.extend(
            f"{self.relative(path)}: ContextMenu actual adapter path is incomplete"
            for path in required_paths
            if not path.exists()
        )
        if types_path.exists():
            fields = self.public_struct_fields(
                self.read(types_path), "ContextMenuPresentation"
            )
            forbidden_dto_tokens = ("UiRect", "anchor", "x:", "y:", "bounds", "viewport")
            failures.extend(
                f"{self.relative(types_path)}: controlled ContextMenu presentation must not expose pixel DTO `{token}`"
                for token in forbidden_dto_tokens
                if token in fields
            )
        if adapter_path.exists():
            adapter_source = self.read(adapter_path)
            required_tokens = (
                "EguiContextMenuAdapter",
                "egui::Area",
                "ContextMenuPlacementResolver",
                "ContextMenuTypeAheadBuffer",
                "TextSurfaceContextTargetAnchor",
                "request_open",
            )
            failures.extend(
                f"{self.relative(adapter_path)}: ContextMenu actual adapter missing `{token}`"
                for token in required_tokens
                if token not in adapter_source
            )
            forbidden_tokens = (
                "katana_language_editor",
                "katana_document_viewer",
                "KatanA",
                "KLE",
                "KDV",
                "Markdown",
                "clipboard",
                "egui::menu",
                "menu_button(",
            )
            failures.extend(
                f"{self.relative(adapter_path)}: ContextMenu actual adapter must not contain `{token}`"
                for token in forbidden_tokens
                if token in adapter_source
            )
        for path in (compositor_types, compositor_paint):
            if path.exists() and "ContextMenu" not in self.read(path):
                failures.append(
                    f"{self.relative(path)}: artifact compositor must include ContextMenu plan refs"
                )
        required_storybook_tokens = (
            "EguiContextMenuAdapter",
            "EguiTextSurfaceAdapter",
            "egui::RawInput",
            "ArtifactCompositor::compose",
            "actual_egui_context_menu_storybook_integration_is_repeatable",
            "AccessKitActionRequest",
        )
        storybook_source = "\n".join(self.read(path) for path in storybook_sources)
        failures.extend(
            "crates/katana-ui-core-storybook/src/visual/context_menu_surface: "
            f"ContextMenu actual Storybook evidence missing `{token}`"
            for token in required_storybook_tokens
            if token not in storybook_source
        )
        forbidden_storybook_tokens = (
            "egui::Area",
            "egui::menu",
            "menu_button(",
            "ContextMenuAction::",
            "ContextMenuAnchor::Pointer",
            "painter.text(",
            "painter().text(",
        )
        for token in forbidden_storybook_tokens:
            if token in storybook_source:
                failures.append(
                    "crates/katana-ui-core-storybook/src/visual/context_menu_surface: "
                    f"consumer ContextMenu geometry or direct core dispatch `{token}` is forbidden"
                )
        return failures

    def text_command_surface_artifact_order_ownership_failures(self) -> list[str]:
        """Keep root artifact order private and read-only to consumers."""
        types = self.root / "crates/katana-ui-core/src/egui/text_command_surface/types.rs"
        if not types.exists():
            return []
        source = self.read(types)
        failures: list[str] = []
        if re.search(
            r"(?m)^\s*pub(?:\([^)]*\))?\s+artifact_order\s*:\s*Vec<EguiTextCommandSurfaceChild>",
            source,
        ):
            failures.append(
                f"{self.relative(types)}: EguiTextCommandSurfaceOutput must not expose mutable public artifact_order storage"
            )
        required_accessor = "pub fn artifact_order(&self) -> &[EguiTextCommandSurfaceChild]"
        if required_accessor not in source:
            failures.append(
                f"{self.relative(types)}: EguiTextCommandSurfaceOutput must expose read-only `{required_accessor}`"
            )
        for token in ("pub fn artifact_order_mut", "pub fn set_artifact_order"):
            if token in source:
                failures.append(
                    f"{self.relative(types)}: EguiTextCommandSurfaceOutput must not expose mutable artifact order API `{token}`"
                )
        return failures
