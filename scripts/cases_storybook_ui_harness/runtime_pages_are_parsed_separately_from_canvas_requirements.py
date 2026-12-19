import tempfile
from pathlib import Path
from storybook_ui_harness_sources import StorybookUiHarnessSources
from .context import StorybookUiHarness
from .minimal_manifest import write_minimal_manifest
from .minimal_repo import write_minimal_repo
from .runtime_page_fixture import write_runtime_page_fixture, write_text_command_root_runtime_fixture
from .text import write_text
from .visual_window_interaction_button_operation_fixture import option_contract_source


class RuntimePagesAreParsedSeparatelyFromCanvasRequirementsMethods:
    def test_runtime_pages_are_parsed_separately_from_canvas_requirements(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core-storybook/src/requirements.rs",
                'const CANVAS_REQUIRED_PAGES: &[&str] = &["text", "button"];\n'
                'const INTERACTIVE_RUNTIME_PAGES: &[&str] = &["command-chrome"];\n',
            )

            sources = StorybookUiHarnessSources(root)

            self.assertEqual(["text", "button"], sources.required_pages())
            self.assertEqual(["command-chrome"], sources.interactive_runtime_pages())

    def test_rejects_runtime_page_without_eframe_dispatch_or_shared_surface(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_runtime_page_fixture(root)

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "command-chrome: runtime contract missing `command_chrome_runtime::open_window` "
                "in crates/katana-ui-core-storybook/src/visual/window.rs",
                failures,
            )
            self.assertIn(
                "command-chrome: runtime contract missing `EguiCommandChromeAdapter` "
                "in crates/katana-ui-core-storybook/src/visual/command_chrome_surface.rs",
                failures,
            )

    def test_accepts_text_command_root_with_strict_facade_artifact_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_text_command_root_runtime_fixture(root)

            self.assertEqual([], StorybookUiHarness(root).failures())

    def test_rejects_text_command_root_without_facade_mp4_or_manifest_evidence(self) -> None:
        required_tokens = (
            (
                "EguiTextCommandSurfaceHostProjectionEncoder::token",
                "crates/katana-ui-core-storybook/src/visual/text_command_root_storybook.rs",
            ),
            (
                '"framemd5"',
                "crates/katana-ui-core-storybook/src/visual/text_command_root_storybook.rs",
            ),
            (
                '"text-command-root-manifest.json"',
                "crates/katana-ui-core-storybook/src/visual/text_command_root_storybook.rs",
            ),
            (
                "compatibility_types_are_hidden",
                "crates/katana-ui-core/tests/egui_host_root_facade_contract.rs",
            ),
            (
                "full_root_storybook_uses_only_the_public_facade_root",
                "crates/katana-ui-core-storybook/src/visual/text_command_root_storybook_tests.rs",
            ),
        )
        for missing_token, expected_path in required_tokens:
            with self.subTest(missing_token=missing_token), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
                write_text_command_root_runtime_fixture(root, missing_token=missing_token)

                failures = StorybookUiHarness(root).failures()

                self.assertIn(
                    "text-command-root: runtime contract missing "
                    f"`{missing_token}` in {expected_path}",
                    failures,
                )

    def test_rejects_runtime_page_in_canvas_menu_preset_or_manifest(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            write_runtime_page_fixture(root, complete=True)
            write_text(
                root / "crates/katana-ui-core-storybook/src/catalog/story_paths_runtime.rs",
                'StoryPath { page: "command-chrome" }\n',
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs",
                '"command-chrome" => &["a", "b", "c", "d"],\n',
            )
            write_minimal_manifest(root, pages=("text", "button", "command-chrome"))

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "command-chrome: interactive runtime page must not appear in the Canvas menu",
                failures,
            )
            self.assertIn(
                "command-chrome: interactive runtime page must not use Canvas preset labels",
                failures,
            )
            self.assertIn(
                "command-chrome: interactive runtime page must not appear in the Canvas manifest",
                failures,
            )

    def test_accepts_required_pages_with_presets_options_and_inspector_route(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(
                root,
                option_arm=(
                    '"button" | "text-button" | "svg-button" | "icon-text-button" '
                    "=> &BUTTON_OPTIONS,"
                ),
            )

            self.assertEqual([], StorybookUiHarness(root).failures())

    def test_rejects_missing_option_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
            source = option_contract_source('"button" => &BUTTON_OPTIONS,')
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs",
                source.replace('"text" => &TEXT_OPTIONS,', ""),
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn("text: missing Storybook UI option contract", failures)
