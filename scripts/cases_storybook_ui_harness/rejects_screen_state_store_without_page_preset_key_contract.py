import tempfile
from pathlib import Path
from .context import StorybookUiHarness
from .minimal_repo import write_minimal_repo
from .text import write_text


class RejectsScreenStateStoreWithoutPagePresetKeyContractMethods:
    def test_rejects_screen_state_store_without_page_preset_key_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/window_interaction/state_store.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace("preset_index: usize", "index: usize"),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "Storybook screen state store contract missing token: preset_index: usize",
                failures,
            )

    def test_rejects_screen_state_store_without_instance_key_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = root / "crates/katana-ui-core-storybook/src/visual/window_interaction/state_store.rs"
            source = path.read_text(encoding="utf-8")
            path.write_text(
                source.replace("instance_id: &'static str", "instance: &'static str"),
                encoding="utf-8",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "Storybook screen state store contract missing token: instance_id: &'static str",
                failures,
            )

    def test_rejects_screen_state_store_without_required_page_instance_tests(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            path = (
                root
                / "crates/katana-ui-core-storybook/src/visual/window_interaction/state_store_tests.rs"
            )
            path.write_text("", encoding="utf-8")

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "Storybook screen state store instance test missing token: "
                "every_required_page_keeps_screen_state_instances_separate",
                failures,
            )

    def test_rejects_text_input_singleton_runtime_state(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state.rs",
                "struct StorybookScreenState { text_input_state: UiComponentState }\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/text_input_screen_state.rs",
                "struct TextInputStateStore { instances: BTreeMap<&'static str, TextInputRuntimeState> }\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/screen_state_text_input.rs",
                "fn register_text_input_readonly_block() {}\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "text-input Storybook state must be instance-scoped, not `text_input_state:`",
                failures,
            )

    def test_rejects_text_area_singleton_runtime_state(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/screen_state.rs",
                "struct StorybookScreenState { text_area_value: String }\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/text_area_screen_state.rs",
                "struct TextAreaStateStore { instances: BTreeMap<&'static str, TextAreaRuntimeState> }\n"
                'const DEFAULT_TEXT_AREA_INSTANCE: &str = "text-area.preview";\n',
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area.rs",
                "fn text_area_runtime_for(instance) {}\nfn text_area_runtime_mut_for(instance) {}\n",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area_scroll.rs",
                "fn text_area_runtime_mut_for(instance) {}\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "text-area Storybook state must be instance-scoped, not `text_area_value:`",
                failures,
            )
