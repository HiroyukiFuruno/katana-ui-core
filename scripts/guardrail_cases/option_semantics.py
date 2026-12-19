from .semantic_state import write_semantic_state
from .basic_controls import write_basic_controls
from .navigation_options import write_navigation_options
from .inspector_options import write_inspector_options
from .selection_options import write_selection_options
from .option_registry import write_option_registry
import tempfile
import unittest
from pathlib import Path
from storybook_ui_harness_interaction_assertions import StorybookUiInteractionHarness
from .fixtures import write_text


class OptionSemanticsTest(unittest.TestCase):
    def test_rejects_option_semantic_state_guard_gap(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            write_text(base / "screen_state_setting_semantics.rs", "fn semantic_setting_state() {}\n")
            write_text(base / "screen_state.rs", "fn register() {}\n")
            write_text(base / "visual_interaction_toolbar_options_tests.rs", "fn test() {}\n")
            write_text(base / "mod.rs", "")

            failures = (
                StorybookUiInteractionHarness(root)
                .option_semantic_state_contract_failures()
            )

            self.assertTrue(
                any("semantic state mapper missing token" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("settings registration must use semantic option state" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("color-picker option semantic state test is missing" in it for it in failures),
                failures,
            )

    def test_accepts_option_semantic_state_guard_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            base = root / "crates/katana-ui-core-storybook/src/visual"
            write_semantic_state(base)
            write_basic_controls(base)
            write_navigation_options(base)
            write_inspector_options(base)
            write_selection_options(base)
            write_option_registry(base)

            failures = (
                StorybookUiInteractionHarness(root)
                .option_semantic_state_contract_failures()
            )

            self.assertEqual([], failures)
