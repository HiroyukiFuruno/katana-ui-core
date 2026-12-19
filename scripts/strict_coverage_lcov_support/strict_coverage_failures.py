import sys
from pathlib import Path
from .strict_coverage_assessment import strict_coverage_assessment


def strict_coverage_failures(report: str) -> list[str]:
    return strict_coverage_assessment(report)[0]


def strict_coverage_diagnostics(report: str) -> list[str]:
    return strict_coverage_assessment(report)[1]


def self_test() -> int:
    good = "SF:src/lib.rs\nDA:1,2\nLF:1\nLH:1\nFNF:1\nFNH:1\nend_of_record\n"
    bad_line = "SF:src/lib.rs\nDA:1,0\nLF:1\nLH:0\nFNF:1\nFNH:1\nend_of_record\n"
    mismatched_line_totals = "SF:src/lib.rs\nDA:1,2\nLF:52\nLH:51\nFNF:1\nFNH:1\nend_of_record\n"
    bad_function = "SF:src/lib.rs\nDA:1,2\nLF:1\nLH:1\nFNF:2\nFNH:1\nend_of_record\n"
    if strict_coverage_failures(good):
        print("strict LCOV self-test rejected covered data", file=sys.stderr)
        return 1
    if not strict_coverage_failures(bad_line):
        print("strict LCOV self-test accepted uncovered line data", file=sys.stderr)
        return 1
    if strict_coverage_failures(mismatched_line_totals):
        print("strict LCOV self-test rejected covered DA data", file=sys.stderr)
        return 1
    if not strict_coverage_diagnostics(mismatched_line_totals):
        print("strict LCOV self-test did not report mismatched LF/LH totals", file=sys.stderr)
        return 1
    if not strict_coverage_failures(bad_function):
        print("strict LCOV self-test accepted uncovered function data", file=sys.stderr)
        return 1
    if not strict_coverage_failures(""):
        print("strict LCOV self-test accepted an empty report", file=sys.stderr)
        return 1
    return 0


def main() -> int:
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    if len(sys.argv) != 2:
        print("usage: assert-strict-coverage-lcov.py <coverage.lcov>", file=sys.stderr)
        return 2
    try:
        report = Path(sys.argv[1]).read_text(encoding="utf-8")
    except OSError as error:
        print(f"strict LCOV report could not be read: {error}", file=sys.stderr)
        return 1
    failures, diagnostics = strict_coverage_assessment(report)
    if diagnostics:
        print(f"strict LCOV line-total diagnostics: {len(diagnostics)} file(s)", file=sys.stderr)
        print("\n".join(diagnostics), file=sys.stderr)
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    print("strict LCOV coverage passed")
    return 0
