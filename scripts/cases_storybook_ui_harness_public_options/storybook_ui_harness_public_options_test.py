import unittest
from .accepts_toolbar_public_option_when_storybook_inspector_option_exists import (
    AcceptsToolbarPublicOptionWhenStorybookInspectorOptionExistsMethods,
)
from .rejects_button_command_public_option_without_storybook_option import (
    RejectsButtonCommandPublicOptionWithoutStorybookOptionMethods,
)


class StorybookUiHarnessPublicOptionsTest(
    RejectsButtonCommandPublicOptionWithoutStorybookOptionMethods,
    AcceptsToolbarPublicOptionWhenStorybookInspectorOptionExistsMethods,
    unittest.TestCase,
):
    pass
