from pathlib import Path
from .runtime_page_fixture import minimal_manifest_evidence
from .text import write_text


def write_minimal_manifest(root: Path, pages: tuple[str, ...]) -> None:
    entries = ",\n".join(
        "{"
        f'"page":"{page}",'
        '"group":"test",'
        '"engine":"clickable",'
        '"public_props_options":["storybook_ui_option_contract::options_for_page"],'
        '"state":["screen_state"],'
        '"action":["preview_action"],'
        '"event":["interaction_event"],'
        '"callback":["core_callback"],'
        '"required_operations":["pointer","focus","hover"],'
        '"tests":{'
        '"window_interaction":["shared:window_interaction::required_page_tests"],'
        '"visual_interaction":["shared:visual_interaction_tests"],'
        '"guard":["shared:guard"]'
        "},"
        '"audit_status":"partial",'
        '"evidence":['
        + minimal_manifest_evidence(page)
        + "],"
        '"gaps":["not a full fixture"]'
        "}"
        for page in pages
    )
    write_text(
        root / "docs/storybook-77ui-interaction-manifest.json",
        "{"
        '"schema_version":1,'
        '"policy":{'
        '"harness_scope":"core_public_api_harness",'
        '"uses_storybook_only_state":false,'
        '"uses_inspector_only_change":false,'
        '"uses_preset_label_only_change":false,'
        '"bypasses_core_public_api":false'
        "},"
        f'"ui":[{entries}]'
        "}\n",
    )


def write_progress_manifest(root: Path, evidence: tuple[str, ...]) -> None:
    evidence_json = ",".join(f'"{item}"' for item in evidence)
    write_text(
        root / "docs/storybook-77ui-interaction-manifest.json",
        "{"
        '"schema_version":1,'
        '"policy":{'
        '"harness_scope":"core_public_api_harness",'
        '"uses_storybook_only_state":false,'
        '"uses_inspector_only_change":false,'
        '"uses_preset_label_only_change":false,'
        '"bypasses_core_public_api":false'
        "},"
        '"ui":[{'
        '"page":"progress-bar",'
        '"group":"atoms",'
        '"engine":"layout_alignment",'
        '"public_props_options":["storybook_ui_option_contract::options_for_page"],'
        '"state":["progress state"],'
        '"action":["progress action"],'
        '"event":["progress event"],'
        '"callback":["core callback"],'
        '"required_operations":["pointer"],'
        '"tests":{'
        '"window_interaction":["shared:window_interaction::required_page_tests"],'
        '"visual_interaction":["shared:visual_interaction_progress_bar"],'
        '"guard":["shared:guard"]'
        "},"
        '"audit_status":"verified",'
        f'"evidence":[{evidence_json}],'
        '"gaps":[]'
        "}]"
        "}\n",
    )


def write_leaf_change(root: Path, change: str) -> None:
    write_text(root / f"openspec/changes/{change}/.openspec.yaml", "schema: spec-driven\n")
    write_text(root / f"openspec/changes/{change}/proposal.md", "# Proposal\n")
    write_text(root / f"openspec/changes/{change}/tasks.md", "# Tasks\n")
    write_text(root / f"openspec/changes/{change}/specs/{change}/spec.md", "## ADDED Requirements\n")
