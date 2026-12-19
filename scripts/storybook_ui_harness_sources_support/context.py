from __future__ import annotations
import re


PAGE_TOKEN = re.compile(r'"([a-z0-9-]+)"')
PAGE_LIST_BLOCK = re.compile(
    r"const\s+(?P<name>[A-Z_]+):\s*&\[\s*&str\s*\]\s*=\s*&\[(?P<body>.*?)\];",
    re.S,
)
LABEL_TOKEN = re.compile(r'"([^"]+)"')
STORY_PATH_PAGE = re.compile(r'page:\s*"([a-z0-9-]+)"')
LEAF_CHANGE_ROW = re.compile(
    r"\|\s*[^|]+\|\s*`([a-z0-9-]+)`\s*\|\s*`(storybook-page-[a-z0-9-]+)`\s*\|"
)
LEAF_CHANGE_STATUS_ROW = re.compile(
    r"\|\s*[^|]+\|\s*`([a-z0-9-]+)`\s*\|\s*`(storybook-page-[a-z0-9-]+)`\s*\|[^|]*\|\s*([^|]+)\|"
)
PRIORITY_ROW = re.compile(
    r"\|\s*(SB-\d{3})\s*\|\s*`([a-z0-9-]+)`\s*\|\s*`(storybook-page-[a-z0-9-]+)`\s*\|"
)
SPLIT_SUMMARY_COUNT = re.compile(r"`draw_page` page 別描画(あり|未作成):\s*(\d+)")
DEDICATED_PAGE_ARM = re.compile(r'((?:"[a-z0-9-]+"(?:\s*\|\s*)?)+)\s*=>\s*')
OPTION_ARM = re.compile(
    r'((?:"[a-z0-9-]+"(?:\s*\|\s*)?)+)\s*=>\s*(?:&([A-Z_]+)|\{\s*&([A-Z_]+)\s*\})',
    re.S,
)
PRESET_ARM = re.compile(
    r'((?:"[a-z0-9-]+"(?:\s*\|\s*)?)+)\s*=>\s*(?:Some\(\s*)?(?:\{\s*)?&\[(.*?)\]',
    re.S,
)
OPTION_ARRAY = re.compile(
    r"const\s+([A-Z_]+):\s+\[StorybookUiOptionContract;\s+\d+\]\s*=\s*\[(.*?)\];",
    re.S,
)
OPTION_SETTING = re.compile(r'StorybookUiOptionContract::new\(\s*"([^"]+)"')
MODULE_DECLARATION = re.compile(
    r'(?:#\[path\s*=\s*"(?P<path>[^"]+)"\]\s*)?mod\s+(?P<name>[A-Za-z_]\w*)\s*;',
    re.S,
)
MODULE_REFERENCE = re.compile(r'(?<![A-Za-z0-9_])(?:(?:super|self)::)?(?P<name>[A-Za-z_]\w*)::')
