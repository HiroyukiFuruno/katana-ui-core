import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_storybook_live_component_contract, write_text


class SelectionActionsTest(unittest.TestCase):
    def test_rejects_storybook_text_area_without_core_action_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area.rs",
                "struct TextAreaRuntime;\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("core TextAreaAction", failures[0])

    def test_accepts_storybook_input_core_action_bridges(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_text_input.rs",
                "Input::new UiAction::input_value ComponentAction "
                "apply_core_text_input_value\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area.rs",
                "struct TextAreaRuntime;\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area_core.rs",
                "TextArea::new TextAreaAction TextAreaActionOutcome "
                "apply_text_area_action\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual([], failures)

    def test_rejects_storybook_search_box_without_core_action_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/search_box_screen_state.rs",
                "struct SearchBoxRuntime;\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual(5, len(failures))
            self.assertIn("search-box core bridge", failures[0])

    def test_rejects_storybook_selection_without_core_action_bridge(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/selection_screen_state.rs",
                "struct SelectionScreenState;\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("selection controls", failures[0])

    def test_accepts_storybook_molecule_core_action_bridges(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_storybook_live_component_contract(root)
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/search_box_screen_state.rs",
                "SearchBox::new UiAction::input_value UiAction::search_submitted "
                "UiAction::clear_value ComponentAction\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/selection_screen_state.rs",
                "struct SelectionScreenState;\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/selection_screen_state_core.rs",
                "SelectBox::new ComboBox::new SelectionList::new "
                "UiAction::select_box_selected UiAction::set_selected_index "
                "ComponentAction\n",
            )

            failures = KucGuardrails(root).storybook_live_component_contract_failures()

            self.assertEqual([], failures)
