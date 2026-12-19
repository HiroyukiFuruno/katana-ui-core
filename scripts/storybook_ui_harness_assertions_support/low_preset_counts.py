from __future__ import annotations
from .context import MIN_PRESET_COUNT


class LowPresetCountsMethods:
    @staticmethod
    def low_preset_counts(required: list[str], preset_counts: dict[str, int]) -> list[str]:
        return [
            f"{page}: Storybook presets must expose at least {MIN_PRESET_COUNT} tabs"
            for page in required
            if preset_counts.get(page, 0) < MIN_PRESET_COUNT
        ]

    @staticmethod
    def option_preset_count_failures(
        required: list[str],
        option_pages: dict[str, str],
        option_counts: dict[str, int],
        preset_counts: dict[str, int],
    ) -> list[str]:
        failures: list[str] = []
        for page in required:
            target = option_pages.get(page)
            option_count = option_counts.get(target, 0) if target is not None else 0
            preset_count = preset_counts.get(page, 0)
            if option_count > 0 and preset_count < option_count:
                failures.append(
                    f"{page}: Storybook preset tabs must cover every option contract "
                    f"({preset_count} presets < {option_count} options)"
                )
        return failures

    def text_input_runtime_state_failures(self) -> list[str]:
        screen_state = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/screen_state.rs"
        )
        runtime_state = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/text_input_screen_state.rs"
        )
        interaction_state = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/screen_state_text_input.rs"
        )
        if not screen_state and not runtime_state and not interaction_state:
            return []
        failures: list[str] = []
        forbidden = (
            "text_input_state:",
            "text_input_uses_live_value:",
            "text_input_caret_visible:",
        )
        for token in forbidden:
            if token in screen_state:
                failures.append(f"text-input Storybook state must be instance-scoped, not `{token}`")
        required = (
            "TextInputStateStore",
            "BTreeMap<&'static str, TextInputRuntimeState>",
        )
        for token in required:
            if token not in runtime_state:
                failures.append(f"text-input Storybook runtime state missing instance store token: {token}")
        if "register_text_input_readonly_block" not in interaction_state:
            failures.append("text-input Storybook keyboard path must block readonly mutation")
        return failures

    def text_area_runtime_state_failures(self) -> list[str]:
        screen_state = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/screen_state.rs"
        )
        runtime_state = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/text_area_screen_state.rs"
        )
        interaction_state = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/screen_state_text_area.rs"
        )
        query_state = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/screen_state_text_area_queries.rs"
        )
        scroll_state = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/screen_state_text_area_scroll.rs"
        )
        if not screen_state and not runtime_state and not interaction_state and not scroll_state:
            return []
        failures: list[str] = []
        forbidden = (
            "text_area_value:",
            "text_area_focused:",
            "text_area_uses_live_value:",
            "text_area_caret_visible:",
            "text_area_wrap_enabled:",
            "text_area_resize_enabled:",
            "text_area_vertical_scroll_enabled:",
            "text_area_horizontal_scroll_enabled:",
            "text_area_scroll_offset:",
            "text_area_scroll_x_offset:",
            "text_area_resize_width_delta:",
            "text_area_resize_height_delta:",
        )
        for token in forbidden:
            if token in screen_state:
                failures.append(f"text-area Storybook state must be instance-scoped, not `{token}`")
        required = (
            "TextAreaStateStore",
            "BTreeMap<&'static str, TextAreaRuntimeState>",
            "DEFAULT_TEXT_AREA_INSTANCE",
        )
        for token in required:
            if token not in runtime_state:
                failures.append(f"text-area Storybook runtime state missing instance store token: {token}")
        if "text_area_runtime_mut_for(" not in interaction_state + scroll_state:
            failures.append("text-area Storybook keyboard and scroll paths must mutate runtime store")
        if "text_area_runtime_for(" not in interaction_state + query_state:
            failures.append("text-area Storybook preview state must read runtime store")
        return failures

    def preset_tab_label_layout_failures(self) -> list[str]:
        tab_source = self.read_optional("crates/katana-ui-core-storybook/src/visual/preset_tabs.rs")
        label_source = self.read_optional(
            "crates/katana-ui-core-storybook/src/visual/preset_tab_label.rs"
        )
        if not tab_source and not label_source:
            return []
        contracts = (
            ("tab", tab_source, ("preset_tab_label::fit", "with_clip")),
            (
                "label",
                label_source,
                ("measure_width", "TRUNCATION_MARKER", "measured_width_for_test"),
            ),
        )
        failures: list[str] = []
        for label, source, tokens in contracts:
            if not source:
                failures.append(f"preset tab {label} label layout contract file is missing")
                continue
            failures.extend(
                f"preset tab labels must be measured and clipped inside each tab: missing {token}"
                for token in tokens
                if token not in source
            )
        return failures
