import tempfile
import unittest
from pathlib import Path
from kuc_workspace_tab_guardrails import WorkspaceTabGuardrails
from .fixtures import write_text


class TabKeyboardTest(unittest.TestCase):
    def test_rejects_storybook_tabs_keyboard_without_core_route(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            core = root / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar"
            write_text(core / "keyboard.rs", "fn keyboard() {}\n")
            write_text(core / "tests/keyboard_contract.rs", "fn test() {}\n")
            write_text(base / "window_keyboard.rs", "fn apply_keyboard() {}\n")
            write_text(base / "window_interaction/tabs_keyboard.rs", "fn shortcut() {}\n")
            write_text(base / "screen_state_tabs_keyboard.rs", "fn keyboard() {}\n")
            write_text(base / "screen_state_tabs_bridge.rs", "fn bridge() {}\n")
            write_text(base / "visual_interaction_tabs_keyboard_tests.rs", "fn test() {}\n")
            write_text(
                base / "visual_interaction_closeable_tab_strip_keyboard_tests.rs",
                "fn test() {}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertGreaterEqual(len(failures), 8)
            self.assertTrue(
                any("tabs keyboard route" in it for it in failures),
                failures,
            )

    def test_accepts_storybook_tabs_keyboard_with_core_route(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            core = root / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar"
            write_text(
                core / "keyboard.rs",
                "fn keyboard() {\n"
                "    WorkspaceTabKeyboardInput::NextTab;\n"
                "    WorkspaceTabKeyboardInput::PreviousTab;\n"
                "    WorkspaceTabKeyboardInput::SelectLastVisible;\n"
                "}\n",
            )
            write_text(
                core / "tests/keyboard_contract.rs",
                "fn keyboard_ctrl_tab_cycles_visible_tabs() {}\n"
                "fn keyboard_shift_ctrl_tab_cycles_backwards() {}\n"
                "fn keyboard_digit_zero_selects_last_visible_tab() {}\n",
            )
            write_text(
                base / "window_keyboard.rs",
                "fn tabs_keyboard_shortcut() {\n"
                "    apply_tabs_keyboard_shortcut(); command_or_control; Key::LeftSuper;\n"
                "}\n",
            )
            write_text(
                base / "window_interaction/tabs_keyboard.rs",
                "fn apply_tabs_keyboard_shortcut() {\n"
                "    is_tab_story_page(); page == \"closeable-tab-strip\";\n"
                "    CloseableTabKeyboardInput::from_shortcut();\n"
                "    register_tabs_keyboard_input();\n"
                "    tabs_drag_target.take();\n"
                "    register_tabs_drag_end(&target.tab_id, false);\n"
                "}\n",
            )
            write_text(
                base / "screen_state_tabs_keyboard.rs",
                "fn apply_keyboard_input() {\n"
                "    apply_core_tab_keyboard_input();\n"
                "    CloseableTabKeyboardInput::CloseActiveTab;\n"
                "    tab_keyboard_select_visible; tab_keyboard_close;\n"
                "}\n",
            )
            write_text(
                base / "screen_state_tabs_bridge.rs",
                "fn register_tabs_keyboard_input() {\n"
                "    self.tabs.apply_keyboard_input(input);\n"
                "}\n",
            )
            write_text(
                base / "visual_interaction_tabs_keyboard_tests.rs",
                "fn tabs_keyboard_shortcuts_route_through_storybook_window_interaction() {\n"
                "    CloseableTabKeyboardShortcut;\n"
                "    CloseableTabKey::Digit(2);\n"
                "    closeable_tab_close_requested;\n"
                "    CloseableTabKey::Escape;\n"
                "}\n",
            )
            write_text(
                base / "visual_interaction_closeable_tab_strip_keyboard_tests.rs",
                "fn closeable_tab_strip_keyboard_shortcuts_route_through_storybook_window_interaction() {\n"
                "    CloseableTabKeyboardShortcut;\n"
                "    CloseableTabKey::Digit(2);\n"
                "    CloseableTabKey::Tab;\n"
                "    closeable_tab_close_requested;\n"
                "}\n",
            )

            failures = WorkspaceTabGuardrails(root).failures()

            self.assertEqual([], failures)
