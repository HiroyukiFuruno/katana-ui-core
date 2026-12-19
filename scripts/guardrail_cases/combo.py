import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class ComboTest(unittest.TestCase):
    def test_rejects_combo_only_selection_api_in_shared_choice_macro(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/choice.rs",
                "macro_rules! choice_molecule {\n"
                "    () => { pub fn input_value(mut self) -> Self { self } };\n"
                "}\n"
                "choice_molecule!(SelectBox);\n"
                "impl ComboBox { pub fn input_value(mut self) -> Self { self } }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/accessors.rs",
                "macro_rules! selection_accessors {\n"
                "    () => { pub fn input_model(&self) -> &str { \"\" } };\n"
                "}\n"
                "selection_accessors!(Breadcrumb);\n"
                "impl ComboBox { pub fn input_model(&self) -> &str { \"\" } }\n",
            )

            failures = KucGuardrails(root).choice_api_boundary_failures()

            self.assertTrue(
                any("combo-only builder `pub fn input_value`" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("combo-only accessor `pub fn input_model`" in it for it in failures),
                failures,
            )

    def test_accepts_combo_only_selection_api_on_combo_box_impl(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/choice.rs",
                "macro_rules! choice_molecule { () => { pub fn item(mut self) -> Self { self } }; }\n"
                "choice_molecule!(SelectBox);\n"
                "impl ComboBox {\n"
                "    pub fn input_value(mut self) -> Self { self }\n"
                "    pub fn filter_result(mut self) -> Self { self }\n"
                "    pub fn free_input(mut self) -> Self { self }\n"
                "}\n"
                "impl Breadcrumb { pub fn crumb_action(mut self) -> Self { self } }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/accessors.rs",
                "macro_rules! selection_accessors { () => { pub fn selected_option(&self) {} }; }\n"
                "selection_accessors!(Breadcrumb);\n"
                "impl ComboBox {\n"
                "    pub fn input_model(&self) -> &str { \"\" }\n"
                "    pub fn filter_results(&self) -> &[ChoiceItem] { &[] }\n"
                "    pub fn allows_free_input(&self) -> bool { false }\n"
                "}\n"
                "impl Breadcrumb { pub fn crumb_action_model(&self) {} }\n"
                "impl Tabs { pub fn icon_action_model(&self) {} }\n"
                "impl SideMenu { pub fn hover_expansion_model(&self) {} }\n"
                "impl SelectionList {\n"
                "    pub fn section_model(&self) {}\n"
                "    pub fn marker_model(&self) {}\n"
                "    pub fn has_more_row(&self) {}\n"
                "}\n",
            )

            failures = KucGuardrails(root).choice_api_boundary_failures()

            self.assertEqual([], failures)
