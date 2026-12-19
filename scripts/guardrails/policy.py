import re
from kuc_openspec_guardrails import KucOpenSpecGuardrails


class PolicyChecks:
    def openspec_evidence_failures(self) -> list[str]:
        return KucOpenSpecGuardrails(self.root).evidence_failures()

    def file_length_review_failures(self) -> list[str]:
        return KucOpenSpecGuardrails(self.root).file_length_review_failures()

    def repo_local_guardrail_policy_failures(self) -> list[str]:
        required_files = (
            self.root / "docs/architecture/ui-separation/owned-ui-task-map.md",
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/quality-gates-contract.md",
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/specs/kuc-quality-gates/spec.md",
        )
        missing_files = [path for path in required_files if not path.exists()]
        if missing_files:
            return [
                f"{self.relative(path)}: KUC repo-local guardrail policy file is missing"
                for path in missing_files
            ]

        combined = "\n".join(self.read(path) for path in required_files)
        required_tokens = (
            "KUC repo",
            "`scripts/`",
            "`kal` 側",
            "KUC-specific guards MUST live in this repository",
            "Storybook is an interactive feedback surface",
        )
        failures = [
            f"KUC repo-local guardrail policy missing token: {token}"
            for token in required_tokens
            if token not in combined
        ]
        forbidden_tokens = (
            "../kal",
            "../katana",
            "/works/private/katana/",
            "kal.json に追記",
            "kal repository changes are required",
        )
        failures.extend(
            f"KUC guardrail policy must not require kal-side edits: {token}"
            for token in forbidden_tokens
            if token in combined
        )
        return failures

    def p2_disposition_failures(self) -> list[str]:
        """Require a reusable P2 disposition template and a complete ledger."""
        template_path = self.root / "docs/reviews/p2-disposition-template.md"
        ledger_path = self.root / "docs/issue-work-batch.md"
        failures: list[str] = []
        if not template_path.exists():
            failures.append(
                "docs/reviews/p2-disposition-template.md: P2 disposition template is missing"
            )
        else:
            template = self.read(template_path)
            required_template_tokens = (
                "# P2 disposition comment template",
                "## Classification",
                "fix",
                "migrate",
                "no-action",
                "Reproduction",
                "Impact",
                "Acceptance criteria",
                "Owner repository",
                "Dependency",
                "Original review thread",
                "Evidence",
            )
            failures.extend(
                f"{self.relative(template_path)}: template missing `{token}`"
                for token in required_template_tokens
                if token not in template
            )

        if not ledger_path.exists():
            return [*failures, "docs/issue-work-batch.md: P2 disposition ledger is missing"]

        ledger = self.read(ledger_path)
        marker = "## P2 disposition ledger"
        if marker not in ledger:
            return [*failures, f"{self.relative(ledger_path)}: missing `{marker}`"]
        section = ledger.split(marker, 1)[1]
        header = (
            "| issue | disposition | reproduction | impact | acceptance | "
            "owner repository | dependency | original review thread | evidence |"
        )
        if header not in section:
            failures.append(f"{self.relative(ledger_path)}: P2 ledger header is invalid")

        rows = [
            line.strip()
            for line in section.splitlines()
            if line.strip().startswith("|") and line.count("|") >= 10
        ]
        data_rows = [line for line in rows if not line.startswith("|---") and line != header]
        if not data_rows:
            failures.append(f"{self.relative(ledger_path)}: P2 disposition ledger has no entries")
        allowed_dispositions = {"fix", "migrate", "no-action"}
        for row in data_rows:
            cells = [cell.strip() for cell in row.strip("|").split("|")]
            if len(cells) != 9:
                failures.append(f"{self.relative(ledger_path)}: P2 ledger row must have 9 fields")
                continue
            issue, disposition, reproduction, impact, acceptance, owner, dependency, thread, evidence = cells
            if not re.fullmatch(r"#\d+", issue):
                failures.append(f"{self.relative(ledger_path)}: invalid P2 issue `{issue}`")
            if disposition not in allowed_dispositions:
                failures.append(
                    f"{self.relative(ledger_path)}: invalid P2 disposition `{disposition}`"
                )
            for label, value in (
                ("reproduction", reproduction),
                ("impact", impact),
                ("acceptance", acceptance),
                ("owner repository", owner),
                ("dependency", dependency),
                ("evidence", evidence),
            ):
                if not value or value == "-":
                    failures.append(f"{self.relative(ledger_path)}: {issue} missing {label}")
            if "https://github.com/" not in thread or "discussion_r" not in thread:
                failures.append(
                    f"{self.relative(ledger_path)}: {issue} must link an original review thread"
                )
        if "P1" not in section or "必須" not in section:
            failures.append(
                f"{self.relative(ledger_path)}: P1 mandatory disposition policy is missing"
            )
        return failures
