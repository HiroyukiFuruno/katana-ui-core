

class GenericUiChecks:
    def generic_rust_ui_boundary_failures(self) -> list[str]:
        failures: list[str] = []
        core_src = self.root / "crates/katana-ui-core/src"
        forbidden_tokens = (
            "KatanaSvgIcon",
            "katana_icons",
            "katana-icons",
            "assets/icons/katana",
            "../katana",
            "/works/private/katana/",
            "crates/katana-ui",
        )
        for path in self.rust_files(core_src):
            source = self.read(path)
            for token in forbidden_tokens:
                if token in source:
                    failures.append(
                        f"{self.relative(path)}: KUC core must stay generic; forbidden Katana-specific token `{token}`"
                    )

        typed_icon = self.root / "crates/katana-ui-core/src/render_model/typed_icon.rs"
        atom_typed = self.root / "crates/katana-ui-core/src/atom/typed.rs"
        workspace_tab_options = (
            self.root
            / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/options.rs"
        )
        generic_app_contract = (
            self.root / "crates/katana-ui-core/tests/generic_rust_app_contract.rs"
        )
        generic_layout_contract = (
            self.root / "crates/katana-ui-core/tests/generic_rust_app_layout_contract.rs"
        )
        generic_action_contract = (
            self.root / "crates/katana-ui-core/tests/generic_rust_app_action_contract.rs"
        )
        required_sources = (
            (typed_icon, ("pub svg_source: String", "pub struct UiIconProps")),
            (
                atom_typed,
                (
                    "leading_svg_icon_slot",
                    "trailing_svg_icon_button",
                    "UiIconProps::new(svg_source)",
                ),
            ),
            (
                workspace_tab_options,
                (
                    "pub icon: Option<UiIconProps>",
                    "pub fn svg_icon(mut self, value: UiIconProps) -> Self",
                    "UiIconProps::new(value)",
                ),
            ),
            (
                generic_app_contract,
                (
                    "generic_rust_app_can_compose_shell_from_public_kuc_api",
                    "generic_app_inputs_keep_internal_state_per_instance",
                    "generic_app_readonly_input_rejects_write_actions",
                    "generic_app_readonly_input_allows_selection_without_write_mutation",
                    "generic_app_readonly_text_area_allows_selection_and_submit_without_write_mutation",
                    "generic_app_tabs_support_add_close_move_group_and_pin_contracts",
                ),
            ),
            (
                generic_layout_contract,
                (
                    "generic_app_can_build_resizable_scrollable_layout_from_public_kuc_api",
                    "generic_app_scroll_area_uses_typed_public_action_and_state",
                    "generic_app_split_pane_uses_typed_public_action_and_state",
                    "generic_app_facade_exposes_theme_state_and_render_context",
                ),
            ),
            (
                generic_action_contract,
                (
                    "generic_app_input_icon_button_invokes_callback_without_mutating_text",
                    "generic_app_disabled_input_blocks_icon_button_callback",
                    "generic_adapter_dispatch_targets_stable_state_id_after_redraw",
                    "generic_adapter_dispatches_closeable_tab_typed_actions",
                    "generic_adapter_dispatches_closeable_tab_context_bulk_actions",
                    "generic_adapter_dispatches_closeable_tab_add_and_group_actions",
                    "generic_adapter_dispatches_closeable_tab_typed_event_log",
                    "generic_adapter_dispatches_closeable_tab_visual_index_selection",
                    "generic_app_tabs_support_bulk_context_actions_from_public_api",
                    "generic_app_tabs_context_commands_map_to_typed_actions",
                    "CloseableTabContextMenu::menu",
                    "CloseableTabContextCommand::from_id",
                    "CloseableTabGroupContextCommand::from_id",
                    "to_group_action",
                    "ContextMenuItem::action",
                    "generic_app_tabs_emit_typed_events_for_pin_and_group_changes",
                ),
            ),
            (
                self.root / "examples/kuc-consumer-app/src/lib.rs",
                (
                    "quick_search: SearchBox",
                    "workspace_select: SelectBox",
                    "symbol_combo: ComboBox",
                ),
            ),
            (
                self.root / "examples/kuc-consumer-app/src/fixtures.rs",
                (
                    "SearchBox::new",
                    "SelectBox::new",
                    "ComboBox::new",
                    ".submit_on_enter(true)",
                    ".free_input(true)",
                ),
            ),
            (
                self.root / "examples/kuc-consumer-app/src/actions.rs",
                (
                    "set_quick_search",
                    "UiAction::search_submitted",
                    "select_workspace",
                    "UiAction::select_box_selected",
                    "select_symbol",
                ),
            ),
            (
                self.root / "examples/kuc-consumer-app/src/queries.rs",
                (
                    "quick_search_query",
                    "workspace_value",
                    "symbol_value",
                ),
            ),
            (
                self.root / "examples/kuc-consumer-app/src/tests.rs",
                (
                    "UiNodeKind::SearchBox",
                    "UiNodeKind::SelectBox",
                    "UiNodeKind::ComboBox",
                    "quick_search_log[0].action",
                    "workspace_value",
                    "symbol_value",
                ),
            ),
        )
        for path, tokens in required_sources:
            if not path.exists():
                failures.append(f"{self.relative(path)}: generic Rust UI boundary file is missing")
                continue
            source = self.read(path)
            failures.extend(
                f"{self.relative(path)}: generic Rust UI boundary missing token: {token}"
                for token in tokens
                if token not in source
            )

        docs = self.guard_docs_source() + "\n" + self.generic_contract_docs_source()
        required_doc_tokens = (
            "汎用 Rust app",
            "KUC 本体は Katana を知ってはならない",
            "Katana は参照実装",
            "外部から渡される `svg_source`",
            "framework 固有依存を排除",
        )
        failures.extend(
            f"generic Rust UI boundary docs missing token: {token}"
            for token in required_doc_tokens
            if token not in docs
        )
        return failures
