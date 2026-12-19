from pathlib import Path
from cases_storybook_ui_harness.minimal_repo import write_minimal_repo
from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text


class TemporaryStorybookRepo:
    def __enter__(self) -> Path:
        import tempfile

        self.directory = tempfile.TemporaryDirectory()
        root = Path(self.directory.name)
        write_minimal_repo(root, option_arm='"button" => &BUTTON_OPTIONS,')
        return root

    def __exit__(self, exc_type, exc, traceback) -> None:
        self.directory.cleanup()


def add_option_page(root: Path, page: str, array_name: str, row: str) -> None:
    path = root / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs"
    source = path.read_text(encoding="utf-8")
    path.write_text(
        f"use super::storybook_ui_runtime_options::{array_name};\n" + source.replace(
            '"button" => &BUTTON_OPTIONS,',
            f'"button" => &BUTTON_OPTIONS, "{page}" => &{array_name},',
        ),
        encoding="utf-8",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/storybook_ui_runtime_options.rs",
        f"const {array_name}: [StorybookUiOptionContract; 4] = ["
        f"{row}"
        'StorybookUiOptionContract::new("b", "0", "1"),'
        'StorybookUiOptionContract::new("c", "0", "1"),'
        'StorybookUiOptionContract::new("d", "0", "1"),];\n',
    )


def add_button_options(root: Path, rows: tuple[str, ...]) -> None:
    path = root / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs"
    source = path.read_text(encoding="utf-8")
    path.write_text(
        source.replace(
            '"button" => &BUTTON_OPTIONS,',
            '"button" | "text-button" | "svg-button" | "icon-text-button" => &BUTTON_OPTIONS,',
        ).replace(
            "const BUTTON_OPTIONS: [StorybookUiOptionContract; 4] = [",
            f"const BUTTON_OPTIONS: [StorybookUiOptionContract; {4 + len(rows)}] = ["
            + "".join(rows),
        ),
        encoding="utf-8",
    )
    preset_path = root / "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs"
    preset_source = preset_path.read_text(encoding="utf-8")
    extra_labels = ",".join(f'"button option {index}"' for index in range(len(rows)))
    preset_path.write_text(
        preset_source.replace(
            '"button" => &["a","b","c","d"]',
            f'"button" => &["a","b","c","d",{extra_labels}]',
        ),
        encoding="utf-8",
    )
