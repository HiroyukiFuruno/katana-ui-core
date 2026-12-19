import importlib.util
from pathlib import Path


MODULE_PATH = Path(__file__).parent.parent.joinpath("assert-storybook-ui-harness.py")
SPEC = importlib.util.spec_from_file_location("assert_storybook_ui_harness", MODULE_PATH)
assert SPEC is not None
MODULE = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(MODULE)
StorybookUiHarness = MODULE.StorybookUiHarness
MANIFEST_MODULE_PATH = Path(__file__).parent.parent.joinpath("storybook_ui_harness_manifest.py")
MANIFEST_SPEC = importlib.util.spec_from_file_location(
    "storybook_ui_harness_manifest", MANIFEST_MODULE_PATH
)
assert MANIFEST_SPEC is not None
MANIFEST_MODULE = importlib.util.module_from_spec(MANIFEST_SPEC)
assert MANIFEST_SPEC.loader is not None
MANIFEST_SPEC.loader.exec_module(MANIFEST_MODULE)
StorybookUiHarnessManifest = MANIFEST_MODULE.StorybookUiHarnessManifest
