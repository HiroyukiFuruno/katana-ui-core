from __future__ import annotations



def pending_entry(
    page: str,
    manual_acceptance_order: int | None,
    dependency_layer: str,
    depends_on: list[str] | None,
) -> dict[str, object]:
    entry: dict[str, object] = {
        "page": page,
        "audit_status": "partial",
        "required_operations": ["pointer"],
        "acceptance_checks": [f"{page}_check"],
        "acceptance_observations": [f"{page} observation"],
        "minimum_observation_frames": 1,
        "gaps": ["manual_acceptance_pending: user confirmation is required"],
    }
    if manual_acceptance_order is not None:
        entry["manual_acceptance_order"] = manual_acceptance_order
    if dependency_layer:
        entry["dependency_layer"] = dependency_layer
    if depends_on is not None:
        entry["depends_on"] = depends_on
    return entry
