import sys
from .context import CONTRACT_DOC, ROOT, TASKS
from .legacy_recheck_source_failures import legacy_recheck_failures, ready_evidence_failures
from .readiness_audit_source_failures import readiness_audit_failures
from .relative import doc_failures, gate_failures, tasks_failures
from .self_test import self_test


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    failures: list[str] = []
    failures.extend(doc_failures())
    failures.extend(readiness_audit_failures())
    failures.extend(legacy_recheck_failures())
    failures.extend(gate_failures())
    failures.extend(tasks_failures())
    failures.extend(ready_evidence_failures((CONTRACT_DOC, TASKS, ROOT / "AGENTS.md")))
    if failures:
        print("storybook consumer contract guard failed", file=sys.stderr)
        for failure in failures:
            print(f"- {failure}", file=sys.stderr)
        return 1
    return 0
