from __future__ import annotations
from typing import Any
import json
from .parse_args import (
    failed_scenario_label,
    image_stats,
    known_evidence_status,
    load_json,
    manifest_manual_acceptance_pending,
    manifest_pages,
    page_has_passed_kind,
    parse_args,
    required_operations,
    resolve_under_root,
    run_snapshot,
    scenario_index,
    snapshot_changed,
)


def main() -> int:
    args = parse_args()
    binary = resolve_under_root(args.binary)
    output = resolve_under_root(args.output)
    manifest = load_json(resolve_under_root(args.manifest))
    audit = load_json(resolve_under_root(args.audit))
    pages = manifest_pages(manifest)
    if args.limit:
        pages = pages[: args.limit]
    themes = [it.strip() for it in args.themes.split(",") if it.strip()]
    presets = [int(it.strip()) for it in args.presets.split(",") if it.strip()]
    snapshot_dir = output / "snapshots"
    if not args.skip_snapshots:
        for item in pages:
            page = item["page"]
            for theme in themes:
                for preset in presets:
                    run_snapshot(
                        binary,
                        snapshot_dir / theme / f"preset-{preset}" / f"{page}.png",
                        page,
                        theme,
                        preset,
                    )
            run_snapshot(
                binary,
                snapshot_dir / "dark" / "clicked" / f"{page}.png",
                page,
                "dark",
                0,
                clicked=True,
            )

    by_page = scenario_index(audit)
    results = []
    blocking_failures = []
    warnings = []
    for scenario in audit.get("scenarios", []):
        if not scenario.get("passed"):
            blocking_failures.append(failed_scenario_label(scenario))
    for item in pages:
        page = item["page"]
        base = snapshot_dir / "dark" / "preset-0" / f"{page}.png"
        light = snapshot_dir / "light" / "preset-0" / f"{page}.png"
        clicked = snapshot_dir / "dark" / "clicked" / f"{page}.png"
        page_result: dict[str, Any] = {
            "page": page,
            "engine": item.get("engine"),
            "audit_status": item.get("audit_status"),
            "manual_acceptance_pending": manifest_manual_acceptance_pending(item),
            "acceptance_checks": item.get("acceptance_checks", []),
            "required_operations": required_operations(manifest, item),
        }
        try:
            stats = image_stats(base)
            page_result["snapshot"] = stats
            if stats["width"] < 1000 or stats["height"] < 700 or stats["file_size"] < 50_000:
                blocking_failures.append(f"{page}: default snapshot looks blank/too sparse")
        except Exception as error:
            blocking_failures.append(f"{page}: default snapshot unreadable: {error}")
            page_result["snapshot_error"] = str(error)
        if light.exists() and base.exists():
            changed = snapshot_changed(base, light)
            page_result["light_dark_changed"] = changed
            if not changed:
                warnings.append(f"{page}: light/dark snapshot hash did not change")
        preset_changes = []
        for preset in presets[1:]:
            candidate = snapshot_dir / "dark" / f"preset-{preset}" / f"{page}.png"
            if candidate.exists() and base.exists():
                preset_changes.append(snapshot_changed(base, candidate))
        page_result["preset_snapshot_changes"] = preset_changes
        if preset_changes and not any(preset_changes):
            warnings.append(f"{page}: first four preset snapshots are identical")
        if clicked.exists() and base.exists():
            page_result["clicked_snapshot_changed"] = snapshot_changed(base, clicked)

        scenarios = by_page.get(page, [])
        page_result["scenario_count"] = len(scenarios)
        page_result["passed_scenario_count"] = sum(1 for it in scenarios if it.get("passed"))
        missing_ops = [
            op for op in page_result["required_operations"] if not page_has_passed_kind(scenarios, op)
        ]
        page_result["missing_required_operation_evidence"] = missing_ops
        if missing_ops:
            blocking_failures.append(f"{page}: missing passed scenario for {', '.join(missing_ops)}")
        known = known_evidence_status(page, scenarios)
        page_result["known_issue_evidence"] = known
        for name, ok in known.items():
            if not ok:
                blocking_failures.append(f"{page}: missing known-issue evidence {name}")
        results.append(page_result)

    report = {
        "schema_version": 1,
        "page_count": len(pages),
        "snapshot_count": len(list(snapshot_dir.rglob("*.png"))),
        "audit_scenario_count": len(audit.get("scenarios", [])),
        "audit_passed_count": sum(1 for it in audit.get("scenarios", []) if it.get("passed")),
        "blocking_failures": blocking_failures,
        "warnings": warnings,
        "pages": results,
    }
    output.mkdir(parents=True, exist_ok=True)
    (output / "storybook-compute-audit-report.json").write_text(
        json.dumps(report, indent=2, ensure_ascii=False)
    )
    print(
        "storybook-compute-audit: "
        f"pages={report['page_count']} snapshots={report['snapshot_count']} "
        f"scenarios={report['audit_scenario_count']} passed={report['audit_passed_count']} "
        f"blocking_failures={len(blocking_failures)} warnings={len(warnings)}"
    )
    if blocking_failures:
        for failure in blocking_failures[:50]:
            print(f"BLOCKING {failure}")
        return 1
    return 0
