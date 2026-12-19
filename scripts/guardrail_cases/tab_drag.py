import tempfile
import unittest
from pathlib import Path
from kuc_workspace_tab_guardrails import WorkspaceTabGuardrails
from .fixtures import write_text


class TabDragTest(unittest.TestCase):
    def test_rejects_storybook_context_close_pinned_before_group_order(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_context_close.rs"
            )
            write_text(
                path,
                "fn visual_context_tab_ids(&self) {\n"
                "    self.tabs.iter().filter(|tab| tab.pinned);\n"
                "    for group in &self.groups {}\n"
                "    self.tabs.iter().filter(|tab| !tab.pinned && tab.group_id.is_none());\n"
                "}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertEqual(1, len(failures))
            self.assertIn("core visual tab order", failures[0])

    def test_accepts_storybook_context_close_group_before_pinned_order(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs_context_close.rs"
            )
            write_text(
                path,
                "fn visual_context_tab_ids(&self) {\n"
                "    self.core_visual_tab_ids();\n"
                "}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertEqual([], failures)

    def test_rejects_storybook_tab_move_without_visual_order(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs.rs"
            write_text(
                path,
                "fn move_active_right(&mut self) {\n"
                "    let from = self.tabs.iter().position(|tab| tab.id == self.active_tab_id);\n"
                "    CloseableTabStripAction::MoveTab { to_visual_index: from + 1 };\n"
                "}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertEqual(1, len(failures))
            self.assertIn("shared visual tab order", failures[0])

    def test_accepts_storybook_tab_move_with_visual_order(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = root / "crates/katana-ui-core-storybook/src/visual/screen_state_tabs.rs"
            write_text(
                path,
                "fn move_active_right(&mut self) {\n"
                "    let visual_ids = self.core_visual_tab_ids();\n"
                "    CloseableTabStripAction::MoveTab { to_visual_index: from + 1 };\n"
                "}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertEqual([], failures)

    def test_rejects_storybook_tab_drag_without_core_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            write_text(
                base / "window_interaction/tabs_drag.rs",
                "fn apply_drag_at() { dedicated_tabs::tab_hit_at(); }\n",
            )
            write_text(base / "window_interaction.rs", "fn apply_mouse_click() {}\n")
            write_text(base / "screen_state_tabs_drag.rs", "fn start_drag_tab() {}\n")

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertGreaterEqual(len(failures), 3)
            self.assertTrue(
                any("tab drag must use hit-tested visual order" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("window interaction must route tab drag" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("tab drag state must bridge to core" in it for it in failures),
                failures,
            )

    def test_accepts_storybook_tab_drag_with_core_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            write_text(
                base / "window_interaction/tabs_drag.rs",
                "fn start_at() { dedicated_tabs::tab_hit_at(); register_tabs_drag_start(); }\n"
                "fn apply_drag_at() { drop_visual_index(); register_tabs_drag_move(); }\n"
                "fn release() { register_tabs_drag_end(); }\n",
            )
            write_text(
                base / "window_interaction.rs", 'include!("window_interaction_1.rs");\n'
            )
            write_text(
                base / "window_interaction_1.rs",
                "tabs_drag::start_at(); tabs_drag::apply_drag_at(); tabs_drag::release();\n",
            )
            write_text(
                base / "screen_state_tabs_drag.rs",
                "CloseableTabStripAction::StartDrag\n"
                "CloseableTabStripAction::MoveTab\n"
                "apply_core_tab_drag_end\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertEqual([], failures)
