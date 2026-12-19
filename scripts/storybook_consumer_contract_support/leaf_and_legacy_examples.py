import sys
from .context import LEGACY_RECHECK_DATE_TOKEN
from .legacy_recheck_source_failures import legacy_recheck_source_failures
from .readiness_audit_source_failures import readiness_audit_source_failures


def check_leaf_and_legacy_examples():
    leaf_source = """# Storybook Consumer Contract Readiness Audit
対象: `requirements.rs` と Storybook menu に存在する 2 page

## 集計
- leaf change harness coverage gate 通過: 2（完了根拠ではない）

| group | page | leaf change | 入力元 | page別描画 | 残作業 |
| --- | --- | --- | --- | --- | --- |
| Atoms | `text` | `storybook-page-text` | test | page別描画あり | harness coverage gate 通過 |
| Atoms | `button` | `storybook-page-button` | test | page別描画あり | harness coverage gate 通過 |
"""
    leaf_failures = readiness_audit_source_failures(leaf_source, ("text", "button"))
    if leaf_failures:
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1
    stale_leaf_source = leaf_source.replace("（完了根拠ではない）", "")
    stale_leaf_failures = readiness_audit_source_failures(stale_leaf_source, ("text", "button"))
    if not any("leaf change harness coverage summary" in failure for failure in stale_leaf_failures):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1
    legacy_doc_fixture = """# Legacy 01〜24 Consumer Harness 再評価（2026-05-23）
| legacy id | page | public API | typed props/options | typed state | typed action | typed event | preset | preview | settings | test/guard | visual |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
"""
    valid_row = "| {id} | `page` | `crates/katana-ui-core-storybook/src/requirements.rs` | `crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_01_12.rs` | `crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_01_12.rs` | `crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_01_12.rs` | `crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_01_12.rs` | `crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_01_12.rs` | `crates/katana-ui-core-storybook/tests/legacy_01_24_catalog_contract.rs` | `crates/katana-ui-core-storybook/tests/legacy_01_24_detail_contract.rs` | `crates/katana-ui-core-storybook/tests/legacy_01_24_detail_contract.rs` | `crates/katana-ui-core-storybook/tests/legacy_01_24_catalog_contract.rs` |"
    valid_rows = "\n".join(valid_row.format(id=str(it).zfill(2)) for it in range(1, 24))
    row_24 = (
        "| 24 | `page` | `crates/katana-ui-core-storybook/src/requirements.rs` | "
        "`crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_13_24.rs` | "
        "`crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_13_24.rs` | "
        "`crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_13_24.rs` | "
        "`crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_13_24.rs` | "
        "`crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract/legacy_13_24.rs` | "
        "`crates/katana-ui-core-storybook/tests/legacy_01_24_catalog_contract.rs` | "
        "`crates/katana-ui-core-storybook/tests/legacy_01_24_detail_contract.rs` | "
        "`crates/katana-ui-core-storybook/tests/legacy_01_24_detail_contract.rs` | "
        "`crates/katana-ui-core-storybook/tests/legacy_01_24_catalog_contract.rs` |"
    )
    valid_source = (
        f"{legacy_doc_fixture}{valid_rows}\n"
        f"{row_24}\n"
    )
    if legacy_recheck_source_failures(valid_source):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1

    missing_id_source = valid_source.replace(f"{row_24}\n", "")
    missing_id_failures = legacy_recheck_source_failures(missing_id_source)
    if not any("missing legacy ids: 24" in failure for failure in missing_id_failures):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1

    duplicate_source = valid_source + valid_row.format(id="01") + "\n"
    duplicate_failures = legacy_recheck_source_failures(duplicate_source)
    if not any("duplicate legacy id `01`" in failure for failure in duplicate_failures):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1

    empty_column_source = valid_source.replace("`page`", "", 1)
    empty_column_failures = legacy_recheck_source_failures(empty_column_source)
    if not any("has an empty column" in failure for failure in empty_column_failures):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1

    missing_rs_source = valid_source.replace(
        "crates/katana-ui-core-storybook/tests/legacy_01_24_catalog_contract.rs",
        "docs/storybook-consumer-contract.md",
        1,
    )
    missing_rs_failures = legacy_recheck_source_failures(missing_rs_source)
    if not any("must reference `.rs` evidence" in failure for failure in missing_rs_failures):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1

    missing_path_source = valid_source.replace(
        "crates/katana-ui-core-storybook/src/requirements.rs",
        "docs/legacy-01-24-consumer-recheck.md",
    )
    missing_path_failures = legacy_recheck_source_failures(missing_path_source)
    if not any("missing evidence path `crates/katana-ui-core-storybook/src/requirements.rs`" in failure for failure in missing_path_failures):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1

    missing_date_source = valid_source.replace(LEGACY_RECHECK_DATE_TOKEN, "")
    missing_date_failures = legacy_recheck_source_failures(missing_date_source)
    if not any("missing recheck date" in failure for failure in missing_date_failures):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1
    return 0
