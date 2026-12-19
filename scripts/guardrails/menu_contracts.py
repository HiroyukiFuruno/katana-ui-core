import re


class MenuContractsChecks:
    def text_command_surface_context_menu_root_contract_failures(self) -> list[str]:
        """Keep ContextMenu styling, controlled state, and AccessKit proof in the root."""
        adapter_root = self.root / "crates/katana-ui-core/src/egui"
        types = adapter_root / "text_command_surface/types.rs"
        synchronization = adapter_root / "text_command_surface/synchronization.rs"
        context_menu = adapter_root / "text_command_surface/context_menu.rs"
        test = self.root / "crates/katana-ui-core/tests/text_command_surface/context_menu.rs"
        paths = (types, synchronization, context_menu, test)
        if not any(path.exists() for path in paths):
            return []
        failures: list[str] = []
        failures.extend(
            f"{self.relative(path)}: retained ContextMenu root contract path is incomplete"
            for path in paths
            if not path.exists()
        )
        if not all(path.exists() for path in paths):
            return failures
        types_source = self.read(types)
        synchronization_source = self.read(synchronization)
        context_source = self.read(context_menu)
        test_source = self.read(test)
        required_type_tokens = (
            "pub context_menu: Option<ContextMenuPresentation>",
            "context_menu_raster_style",
            "context_menu_paint_style",
        )
        failures.extend(
            f"{self.relative(types)}: retained ContextMenu presentation contract missing `{token}`"
            for token in required_type_tokens
            if token not in types_source
        )
        required_synchronization_tokens = (
            "value.context_menu",
            "synchronize_context_menu",
        )
        failures.extend(
            f"{self.relative(synchronization)}: retained ContextMenu synchronization missing `{token}`"
            for token in required_synchronization_tokens
            if token not in synchronization_source
        )
        forbidden_style_tokens = (
            "ContextMenuRasterStyle",
            "ContextMenuPaintStyle",
            "FontToken",
            "FontFamily",
            "RGBA",
        )
        failures.extend(
            f"{self.relative(context_menu)}: root ContextMenu style must come from TextCommandSurfaceStyle, not `{token}`"
            for token in forbidden_style_tokens
            if token in context_source
        )
        if re.search(r"\[\s*\d+(?:\s*,\s*\d+){2}", context_source):
            failures.append(
                f"{self.relative(context_menu)}: root ContextMenu style must not contain an in-module color literal"
            )
        required_test_tokens = (
            "context_menu: Some(context_menu)",
            "ContextMenuEvent::TypeAheadMatched",
            "assert_focus_restored",
            "AccessKitActionRequest",
            "assert_context_menu_opened(&accesskit_open)",
        )
        failures.extend(
            f"{self.relative(test)}: actual root ContextMenu test missing `{token}`"
            for token in required_test_tokens
            if token not in test_source
        )
        if not re.search(
            r"assert_menu_closed\(&outside_restored\)(?:\?|);[\s\S]*AccessKitActionRequest[\s\S]*assert_context_menu_opened\(&accesskit_open\)",
            test_source,
        ):
            failures.append(
                f"{self.relative(test)}: AccessKit ContextMenu proof must begin from a closed retained root menu"
            )
        return failures

    def text_command_surface_context_menu_consumer_failures(self) -> list[str]:
        """Reject prospective consumer ownership of root ContextMenu composition."""
        storybook_root = (
            self.root
            / "crates/katana-ui-core-storybook/src/visual/text_command_surface_integration_tests"
        )
        kle_root = (
            self.root.parent
            / "katana-language-editor/crates/katana-language-editor-egui/src"
        )
        consumer_roots = (
            ("KUC Storybook TextCommandSurface", storybook_root),
            ("KLE sibling TextCommandSurface", kle_root),
        )
        failures: list[str] = []
        for consumer_name, consumer_root in consumer_roots:
            sources = [self.read(path) for path in self.rust_files(consumer_root)]
            source = "\n".join(sources)
            if "EguiTextCommandSurfaceAdapter" not in source:
                continue
            if "EguiContextMenuAdapter" in source:
                failures.append(
                    f"{consumer_name}: consumer must use one EguiTextCommandSurfaceAdapter root show API, not sequential EguiContextMenuAdapter composition"
                )
            geometry_tokens = (
                "TextSurfaceContextTargetAnchor",
                "UiContextMenuAnchor",
                "UiContextMenuRect",
                "ContextMenuAnchor::",
                "ContextMenuPlacementResolver",
                "ContextMenuViewport",
                "ContextMenuSize",
                "request_open(",
                "egui::Area",
                ".fixed_pos(",
            )
            failures.extend(
                f"{consumer_name}: consumer ContextMenu target, anchor, rect, or geometry `{token}` is forbidden"
                for token in geometry_tokens
                if token in source
            )
            manual_artifact_tokens = (
                "plans.push(ArtifactPaintPlanRef::ContextMenu",
                ".artifact_order.push(",
                ".artifact_order.insert(",
                ".artifact_order.remove(",
                ".artifact_order.sort(",
                ".artifact_order.reverse(",
                ".artifact_order.extend(",
                ".artifact_order.splice(",
                "artifact_paint_plans().sort",
                "artifact_paint_plans().reverse",
            )
            failures.extend(
                f"{consumer_name}: consumer must not manually compose or reorder ContextMenu artifacts `{token}`"
                for token in manual_artifact_tokens
                if token in source
            )
        return failures
