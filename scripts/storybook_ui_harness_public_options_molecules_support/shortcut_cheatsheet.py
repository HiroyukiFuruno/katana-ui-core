from __future__ import annotations
from storybook_ui_harness_public_option_model import PublicOptionRequirement


class ShortcutCheatsheetMethods:
    @classmethod
    def shortcut_cheatsheet(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            (
                "pub fn new(label: impl Into<String>)",
                "shortcut_cheatsheet.label",
            ),
            ("pub fn group", "shortcut_cheatsheet.groups"),
            (
                "pub fn new(title: impl Into<String>)",
                "shortcut_cheatsheet.group_title",
            ),
            ("pub fn item", "shortcut_cheatsheet.items"),
            (
                "pub fn new(id: impl Into<String>, label: impl Into<String>, combo: KeyCombo)",
                "shortcut_cheatsheet.item_combo",
            ),
            ("pub fn query", "shortcut_cheatsheet.query"),
            ("pub fn group_layout", "shortcut_cheatsheet.group_layout"),
            ("SelectShortcut", "shortcut_cheatsheet.selected"),
            ("pub fn visible_items", "shortcut_cheatsheet.result_count"),
        )
        return cls.for_page("shortcut-cheatsheet", cls.SHORTCUT_CHEATSHEET_SOURCE, mappings)

    @classmethod
    def skeleton_cluster(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            ("pub fn preset", "skeleton_cluster.preset"),
            ("pub fn item", "skeleton_cluster.children"),
            ("pub fn live_region", "skeleton_cluster.live_region"),
            ("pub fn reduced_motion", "skeleton_cluster.reduced_motion"),
        )
        return cls.for_page("skeleton-cluster", cls.SKELETON_CLUSTER_SOURCE, mappings)

    @classmethod
    def status_bar(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            (cls.STATUS_BAR_SOURCE, "pub fn mode", "status_bar.mode"),
            (cls.STATUS_BAR_SOURCE, "pub fn segment", "status_bar.segments"),
            (cls.STATUS_BAR_SOURCE, "pub fn density", "status_bar.density"),
            (cls.STATUS_BAR_MODEL_SOURCE, "pub fn popover", "status_bar.progress_popover"),
            (cls.STATUS_BAR_SOURCE, "pub fn message", "status_bar.message"),
            (cls.STATUS_BAR_SOURCE, "pub fn severity", "status_bar.severity"),
            (cls.STATUS_BAR_SOURCE, "pub fn dismiss_action", "status_bar.dismiss"),
            (
                cls.STATUS_BAR_MODEL_SOURCE,
                "pub fn accessibility_label",
                "status_bar.segment_a11y",
            ),
        )
        return cls.for_page_sources("status-bar", mappings)

    @classmethod
    def toolbar(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            ("pub fn display_mode", "toolbar.display_mode"),
            ("pub fn density", "toolbar.density"),
            ("pub fn overflow_strategy", "toolbar.overflow_strategy"),
            ("pub fn action", "toolbar.actions"),
            ("pub fn group", "toolbar.groups"),
            ("pub fn context_menu_anchor", "toolbar.context_menu_anchor"),
        )
        return (
            *cls.for_page("toolbar", cls.TOOLBAR_SOURCE, mappings),
            *cls.for_page(
                "toolbar",
                cls.TOOLBAR_ACTION_SOURCE,
                (
                    ("pub fn priority", "toolbar.action_priority"),
                    ("pub fn accelerator", "toolbar.action_accelerator"),
                    ("pub fn split", "toolbar.action_split"),
                    ("pub fn group_id", "toolbar.action_group"),
                    ("pub fn tooltip", "toolbar.action_tooltip"),
                    ("pub fn accessibility_label", "toolbar.action_a11y"),
                    ("pub fn disabled", "toolbar.action_disabled"),
                ),
            ),
            *cls.for_page(
                "toolbar",
                cls.TOOLBAR_GROUP_SOURCE,
                (
                    ("pub fn label", "toolbar.group_label"),
                    ("pub fn divider", "toolbar.group_divider"),
                ),
            ),
            *cls.for_page(
                "toolbar",
                cls.TOOLBAR_SPLIT_SOURCE,
                (
                    ("pub fn disabled", "toolbar.split_disabled"),
                    ("pub fn tooltip", "toolbar.split_tooltip"),
                    ("pub fn accessibility_label", "toolbar.split_a11y"),
                ),
            ),
        )

    @classmethod
    def window_control_button_group(cls) -> tuple[PublicOptionRequirement, ...]:
        mappings = (
            ("pub controls:", "window_control.controls"),
            ("pub position:", "window_control.position"),
            ("pub visibility:", "window_control.visibility"),
            ("pub size:", "window_control.size"),
        )
        return cls.for_page(
            "window-control-button-group",
            cls.WINDOW_CONTROL_SOURCE,
            mappings,
        )

    @staticmethod
    def for_page(
        page: str,
        source: str,
        mappings: tuple[tuple[str, str], ...],
    ) -> tuple[PublicOptionRequirement, ...]:
        return tuple(
            PublicOptionRequirement(page, source, token, setting)
            for token, setting in mappings
        )

    @staticmethod
    def for_page_sources(
        page: str,
        mappings: tuple[tuple[str, str, str], ...],
    ) -> tuple[PublicOptionRequirement, ...]:
        return tuple(
            PublicOptionRequirement(page, source, token, setting)
            for source, token, setting in mappings
        )
