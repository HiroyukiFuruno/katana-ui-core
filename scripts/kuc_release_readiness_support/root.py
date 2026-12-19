from pathlib import Path
import re


ROOT = Path(__file__).resolve().parents[2]
CHANGE = ROOT / "openspec/changes/establish-kuc-atoms-molecules-catalog"
TASKS = CHANGE / "tasks.md"
DESIGN = CHANGE / "design.md"
STORYBOOK_SPEC = CHANGE / "specs/kuc-storybook-catalog/spec.md"
QUALITY_SPEC = CHANGE / "specs/kuc-quality-gates/spec.md"
QUALITY_CONTRACT = CHANGE / "quality-gates-contract.md"
LEGACY_DOD = CHANGE / "legacy-01-24-dod.md"
LEGACY_CATALOG_CONTRACT = ROOT / "crates/katana-ui-core-storybook/tests/legacy_01_24_catalog_contract.rs"
STORYBOOK_REQUIREMENT_GATE = ROOT / "scripts/storybook-requirement-gate.sh"
STORYBOOK_INTERACTION_MANIFEST = ROOT / "docs/storybook-77ui-interaction-manifest.json"
STORYBOOK_DEEP_AUDIT_LEDGER = ROOT / "docs/storybook-77ui-deep-audit-ledger.md"
CANONICAL_FILES = (
    CHANGE / "proposal.md",
    DESIGN,
    CHANGE / "quality-gates-contract.md",
    CHANGE / "storybook-catalog-contract.md",
    CHANGE / "core-foundation-contract.md",
    LEGACY_DOD,
    CHANGE / "specs/kuc-core-foundation/spec.md",
    STORYBOOK_SPEC,
    QUALITY_SPEC,
    CHANGE / "specs/kuc-widget-layer/spec.md",
    TASKS,
)
REPOSITORY_POLICY_FILES = CANONICAL_FILES + (
    ROOT / "AGENTS.md",
    ROOT / "README.md",
    ROOT / "docs/directory-structure.md",
    ROOT / "docs/widget-extraction-policy.md",
    ROOT / "docs/ui-separation-plan.md",
    ROOT / "docs/architecture/ui-separation/owned-ui-task-map.md",
    ROOT / "docs/architecture/ui-separation/ui-core-parity-gap.md",
    ROOT / "openspec/changes/README.md",
)
GATE_FILES = (
    ROOT / "Justfile",
    STORYBOOK_REQUIREMENT_GATE,
    ROOT / "scripts/assert-storybook-page-layout.py",
)
CONSUMER_APP_CARGO = ROOT / "examples/kuc-consumer-app/Cargo.toml"
CONSUMER_APP_LIB = ROOT / "examples/kuc-consumer-app/src/lib.rs"
CONSUMER_APP_FIXTURES = ROOT / "examples/kuc-consumer-app/src/fixtures.rs"
CONSUMER_APP_TESTS = ROOT / "examples/kuc-consumer-app/src/tests.rs"
CONSUMER_APP_MAIN = ROOT / "examples/kuc-consumer-app/src/main.rs"
INCOMPLETE_TASK = re.compile(r"^- \[ \] .+", re.MULTILINE)
RELEASE_TRACK_CHANGE = re.compile(r"^\d{2}-add-.+")
NO_IMAGE_POLICY_TERMS = (
    "画像回帰",
    "画像検証",
    "画像証跡",
    "画像差し替え",
    "visual regression",
    "screenshot",
    "screenshots",
    "スクリーンショット",
    "固定SS",
    "目視補助",
    "ユーザー検証",
    "user verification",
    "manual-only",
    "manual operation",
    "snapshot PNG",
)
COMPLETION_EVIDENCE_TERMS = (
    "完了根拠",
    "完了判定",
    "品質ゲート",
    "quality gate",
    "readiness",
    "DoD",
    "evidence",
    "proof",
    "verified",
    "検証",
    "回帰",
    "gate",
)
