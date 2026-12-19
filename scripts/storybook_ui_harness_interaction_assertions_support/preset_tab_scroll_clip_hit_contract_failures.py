from __future__ import annotations



class PresetTabScrollClipHitContractFailuresMethods:
    def preset_tab_scroll_clip_hit_contract_failures(self) -> list[str]:
        scroll_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/preset_tab_scroll.rs"
        )
        tab_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/preset_tabs.rs"
        )
        label_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/preset_tab_label.rs"
        )
        test_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/visual_preset_tab_scroll_tests.rs"
        )
        visual_mod = self.visual_module_graph()
        failures: list[str] = []
        contracts = (
            (
                "preset tab overflow scroll contract",
                scroll_source,
                (
                    "max_scroll_x_for_page",
                    "scroll_delta",
                    "clamp_offset",
                    "viewport_rect",
                    "visible_index_range",
                ),
            ),
            (
                "preset tab current follow contract",
                scroll_source,
                (
                    "ensure_index_visible",
                    "active_index_scroll_x",
                    "tab_left < offset",
                    "tab_right > offset + viewport_width()",
                ),
            ),
            (
                "preset tab clipping contract",
                tab_source,
                (
                    "canvas.with_clip",
                    "preset_tab_label::fit",
                ),
            ),
            (
                "preset tab label fitting contract",
                label_source,
                (
                    "measure_width",
                    "TRUNCATION_MARKER",
                    "measured_width_for_test",
                ),
            ),
            (
                "preset tab hit bounds contract",
                scroll_source,
                (
                    "hit_index_at",
                    "viewport.contains(x, y)",
                    "visual_rect_for_index(page, index, false, scroll_x)",
                    "rect.contains(x, y)",
                ),
            ),
            (
                "preset tab scroll guard tests",
                test_source,
                (
                    "overflowing_preset_tabs_have_horizontal_scroll_range",
                    "visible_preset_tab_rects_stay_fully_inside_viewport",
                    "rendered_preset_tabs_are_clipped_at_preview_right_edge",
                    "external_preset_selection_scrolls_current_tab_into_view",
                    "clicking_scrolled_preset_tab_uses_logical_tab_index",
                    "wheel_over_preset_tabs_scrolls_tabs_without_scrolling_root",
                    "external_render_preset_scrolls_active_overflow_tab_into_view",
                    "apply_scroll_delta_at_for_test",
                    "state.select_preset(last_preset)",
                    "state.scroll_y",
                    "active_tab_is_inside_viewport",
                    "pixel_at(&canvas",
                ),
            ),
            (
                "preset tab scroll guard wiring",
                visual_mod,
                ("visual_preset_tab_scroll_tests",),
            ),
        )
        for label, source, tokens in contracts:
            if not source:
                failures.append(f"{label} is missing")
                continue
            failures.extend(
                f"{label} missing token: {token}"
                for token in tokens
                if token not in source
            )
        return failures
