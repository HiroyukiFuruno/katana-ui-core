#!/usr/bin/env python3
import importlib.util
import tempfile
import unittest
from pathlib import Path


MODULE_PATH = Path(__file__).with_name("assert-storybook-page-layout.py")
SPEC = importlib.util.spec_from_file_location("assert_storybook_page_layout", MODULE_PATH)
assert SPEC is not None
MODULE = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(MODULE)


ENTRY = Path(
    "crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract_tests.rs"
)
STATE_MODULE = Path(
    "crates/katana-ui-core-storybook/src/visual/legacy_01_24_state_isolation_tests.rs"
)


def write(root: Path, relative: Path, source: str) -> None:
    path = root / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(source, encoding="utf-8")


def isolation_source() -> str:
    return """#[test]
fn verifies_isolation() {
    for case in legacy_01_24_contracts() {
        let mut state = StorybookWindowState::default();
        state.select_page(case.page);
        assert!(click_preview(&mut state, case.page));
        assert!(click_settings(&mut state, case.page));
        let stored = state.screen_state.clone();
        let other_preset_index = 1;
        state.select_page(other_page(case.page));
        assert_eq!("idle", state.screen_state.state_label);
        assert_eq!("none", state.screen_state.last_action);
        assert_eq!(0, state.screen_state.settings_revision);
        state.select_page(case.page);
        assert_eq!(
        *stored,
        state.screen_state.clone(),
        "{} page restore",
        );
        state.select_preset(other_preset_index);
        assert_eq!(expected_preset_default_state_label(case.page, other_preset_index), state.screen_state.state_label);
        state.select_preset(stored_preset_index);
        assert_eq!(
        *stored,
        state.screen_state.clone(),
        "{} preset restore",
        );
    }
}
"""


class LegacyStateIsolationGuardTest(unittest.TestCase):
    def test_accepts_wired_page_and_preset_state_assertions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(
                root,
                ENTRY,
                '#[path = "legacy_01_24_state_isolation_tests.rs"]\n'
                "mod legacy_01_24_state_isolation_tests;\n",
            )
            write(root, STATE_MODULE, isolation_source())

            self.assertEqual([], MODULE.legacy_state_isolation_failures(root))

    def test_rejects_disconnected_module_even_when_assertions_exist(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, ENTRY, "mod unrelated;\n")
            write(root, STATE_MODULE, isolation_source())

            self.assertIn(
                "legacy page/preset isolation regression is not wired from its test entrypoint",
                MODULE.legacy_state_isolation_failures(root),
            )

    def test_rejects_missing_preset_restore_assertion(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(
                root,
                ENTRY,
                '#[path = "legacy_01_24_state_isolation_tests.rs"]\n'
                "mod legacy_01_24_state_isolation_tests;\n",
            )
            write(
                root,
                STATE_MODULE,
                isolation_source().replace("state.select_preset(stored_preset_index);", ""),
            )

            self.assertIn(
                "legacy page/preset isolation regression missing assertion evidence: "
                "state.select_preset(stored_preset_index)",
                MODULE.legacy_state_isolation_failures(root),
            )


if __name__ == "__main__":
    unittest.main()
