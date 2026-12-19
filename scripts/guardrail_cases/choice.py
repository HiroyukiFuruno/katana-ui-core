import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class ChoiceTest(unittest.TestCase):
    def test_rejects_specialized_selection_api_in_shared_macros(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/choice.rs",
                "macro_rules! choice_molecule {\n"
                "    () => { pub fn crumb_action(mut self) -> Self { self } };\n"
                "}\n"
                "choice_molecule!(SelectBox);\n"
                "impl Breadcrumb { pub fn crumb_action(mut self) -> Self { self } }\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/options.rs",
                "macro_rules! selection_options {\n"
                "    () => {\n"
                "        pub fn icon_action(mut self) -> Self { self }\n"
                "        pub fn hover_expansion(mut self) -> Self { self }\n"
                "        pub fn section(mut self) -> Self { self }\n"
                "        pub fn marker(mut self) -> Self { self }\n"
                "        pub fn more_row(mut self) -> Self { self }\n"
                "    };\n"
                "}\n"
                "selection_options!(Breadcrumb);\n"
                "impl Tabs { pub fn icon_action(mut self) -> Self { self } }\n"
                "impl SideMenu { pub fn hover_expansion(mut self) -> Self { self } }\n"
                "impl SelectionList {\n"
                "    pub fn section(mut self) -> Self { self }\n"
                "    pub fn marker(mut self) -> Self { self }\n"
                "    pub fn more_row(mut self) -> Self { self }\n"
                "}\n",
            )
            write_text(
                root / "crates/katana-ui-core/src/molecule/selection/accessors.rs",
                "macro_rules! selection_accessors {\n"
                "    () => {\n"
                "        pub fn crumb_action_model(&self) {}\n"
                "        pub fn icon_action_model(&self) {}\n"
                "        pub fn hover_expansion_model(&self) {}\n"
                "        pub fn section_model(&self) {}\n"
                "        pub fn marker_model(&self) {}\n"
                "        pub fn has_more_row(&self) {}\n"
                "    };\n"
                "}\n"
                "selection_accessors!(Breadcrumb);\n"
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

            self.assertTrue(
                any("breadcrumb-only builder `pub fn crumb_action`" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("tabs-only builder `pub fn icon_action`" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("side-menu-only builder `pub fn hover_expansion`" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("selection-list-only builder `pub fn section`" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("breadcrumb-only accessor `pub fn crumb_action_model`" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("tabs-only accessor `pub fn icon_action_model`" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("side-menu-only accessor `pub fn hover_expansion_model`" in it for it in failures),
                failures,
            )
            self.assertTrue(
                any("selection-list-only accessor `pub fn section_model`" in it for it in failures),
                failures,
            )

    def test_accepts_specialized_selection_api_on_target_impls(self) -> None:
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
                root / "crates/katana-ui-core/src/molecule/selection/options.rs",
                "macro_rules! selection_options { () => { pub fn items(&self) {} }; }\n"
                "selection_options!(Breadcrumb);\n"
                "impl Tabs { pub fn icon_action(mut self) -> Self { self } }\n"
                "impl SideMenu { pub fn hover_expansion(mut self) -> Self { self } }\n"
                "impl SelectionList {\n"
                "    pub fn section(mut self) -> Self { self }\n"
                "    pub fn marker(mut self) -> Self { self }\n"
                "    pub fn more_row(mut self) -> Self { self }\n"
                "}\n",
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
