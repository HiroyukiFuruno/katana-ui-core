from pathlib import Path
import re


ROOT = Path(__file__).resolve().parents[2]
CONTRACT_DOC = ROOT / "docs/storybook-consumer-contract.md"
READINESS_AUDIT_DOC = ROOT / "docs/storybook-consumer-readiness-audit.md"
LEGACY_RECHECK_DOC = ROOT / "docs/legacy-01-24-consumer-recheck.md"
TASKS = ROOT / "openspec/changes/establish-kuc-atoms-molecules-catalog/tasks.md"
JUSTFILE = ROOT / "Justfile"
REQUIREMENT_GATE = ROOT / "scripts/storybook-requirement-gate.sh"
REQUIREMENTS_RS = ROOT / "crates/katana-ui-core-storybook/src/requirements.rs"
REQUIRED_DOC_TOKENS = (
    "public API",
    "typed props / options",
    "typed state",
    "typed action",
    "typed event / log",
    "layout bounds",
    "hit target",
    "rendering contract",
    "fallback 禁止",
    "Storybook 専用状態の禁止",
    "目視確認",
    "スクリーンショット",
)
FORBIDDEN_READY_EVIDENCE_PATTERNS = (
    r"Storybook.*(ready|完了).*(目視|スクリーンショット|screenshot)",
    r"(目視|スクリーンショット|screenshot).*(ready|完了根拠|完了判定)",
    r"(fallback|フォールバック).*(ready|完了根拠|完了判定)",
)
ALLOWED_NEGATION_TOKENS = (
    "しない",
    "ない",
    "禁止",
    "ではない",
    "してはならない",
    "ならない",
    "失敗扱い",
    "reject",
)
TASK_REQUIRED_TOKENS = (
    "consumer harness",
    "[/]",
    "[ ]",
    "readiness audit",
)
READY_LINK_TOKENS = (
    "ready",
    "public API",
    "typed props",
    "typed state",
    "typed action",
    "typed event",
    "layout bounds",
    "hit target",
    "rendering contract",
)
READY_STATUS_TOKENS = ("ready", "partial", "not-ready")
LEGACY_RECHECK_HEADERS = (
    "legacy id",
    "page",
    "public api",
    "typed props/options",
    "typed state",
    "typed action",
    "typed event",
    "preset",
    "preview",
    "settings",
    "test/guard",
    "visual",
)
LEGACY_RECHECK_REQUIRED_PATHS = (
    "crates/katana-ui-core-storybook/src/requirements.rs",
    "crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_01_12.rs",
    "crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_13_24.rs",
    "crates/katana-ui-core-storybook/tests/legacy_01_24_catalog_contract.rs",
    "crates/katana-ui-core-storybook/tests/legacy_01_24_detail_contract.rs",
)
LEGACY_RECHECK_DATE_TOKEN = "2026-05-23"
P0_READY_PAGES = (
    "checkbox",
    "radio",
    "select-box",
    "combo-box",
    "search-box",
    "selection-list",
)
CANVAS_REQUIRED_PAGES_BLOCK_PATTERN = re.compile(
    r"const\s+(?:CANVAS_REQUIRED_PAGES|REQUIRED_PAGES):\s*&\[\s*&str\s*\]\s*=\s*&\[(?P<body>.*?)\];",
    flags=re.DOTALL,
)
REQUIRED_COUNT_PATTERN = re.compile(
    r"(?:required\s+(?P<required_count>\d+)\s+pages|存在する\s+(?P<menu_count>\d+)\s+page)",
    flags=re.IGNORECASE,
)
SUMMARY_COUNT_PATTERN = re.compile(
    r"-\s*(?P<status>ready|partial|not-ready):\s*(?P<count>\d+)\s*$",
    flags=re.IGNORECASE | re.MULTILINE,
)
