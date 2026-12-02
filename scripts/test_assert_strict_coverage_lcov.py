#!/usr/bin/env python3
"""Regression tests for strict LCOV physical-DA validation."""

import importlib.util
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
CHECKER = ROOT / "scripts/assert-strict-coverage-lcov.py"

spec = importlib.util.spec_from_file_location("assert_strict_coverage_lcov", CHECKER)
assert spec and spec.loader
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)


def report(*lines: str) -> str:
    return "\n".join((*lines, "end_of_record", ""))


complete = report(
    "SF:src/lib.rs",
    "DA:10,3",
    "DA:11,1",
    "LF:2",
    "LH:2",
    "FNF:1",
    "FNH:1",
)
assert checker.strict_coverage_failures(complete) == []

def llvm_report(line_hit: int) -> str:
    return report(
        "SF:src/rename_delivery.rs",
        *(f"DA:{line_number},1" for line_number in range(1, 165)),
        "LF:172",
        f"LH:{line_hit}",
        "FNF:1",
        "FNH:1",
    )


llvm_complete_with_fewer_da_records = llvm_report(172)
assert checker.strict_coverage_failures(llvm_complete_with_fewer_da_records) == []

llvm_incomplete_with_fewer_da_records = llvm_report(165)
assert checker.strict_coverage_failures(llvm_incomplete_with_fewer_da_records) == []
diagnostics = checker.strict_coverage_diagnostics(llvm_incomplete_with_fewer_da_records)
assert any("coverage line totals differ" in diagnostic for diagnostic in diagnostics)

missing_line_totals = report(
    "SF:src/lib.rs", "DA:10,3", "FNF:1", "FNH:1"
)
failures = checker.strict_coverage_failures(missing_line_totals)
assert any("coverage file has no line totals" in failure for failure in failures)

missing_lh = report("SF:src/lib.rs", "DA:10,3", "LF:1", "FNF:1", "FNH:1")
failures = checker.strict_coverage_failures(missing_lh)
assert any("coverage file has no line totals" in failure for failure in failures)

malformed_line_totals = report(
    "SF:src/lib.rs", "DA:10,3", "LF:not-a-number", "LH:1", "FNF:1", "FNH:1"
)
failures = checker.strict_coverage_failures(malformed_line_totals)
assert any("coverage line totals are malformed" in failure for failure in failures)

negative_line_totals = report(
    "SF:src/lib.rs", "DA:10,3", "LF:-1", "LH:1", "FNF:1", "FNH:1"
)
failures = checker.strict_coverage_failures(negative_line_totals)
assert any("coverage line totals are malformed" in failure for failure in failures)

line_hit_exceeds_found = report(
    "SF:src/lib.rs", "DA:10,3", "LF:1", "LH:2", "FNF:1", "FNH:1"
)
failures = checker.strict_coverage_failures(line_hit_exceeds_found)
assert any("coverage line totals are invalid" in failure for failure in failures)

zero_lf_with_valid_da = report(
    "SF:src/lib.rs", "DA:10,3", "LF:0", "LH:0", "FNF:1", "FNH:1"
)
failures = checker.strict_coverage_failures(zero_lf_with_valid_da)
assert any("coverage line totals are inconsistent" in failure for failure in failures)

lf_fewer_than_da = report(
    "SF:src/lib.rs", "DA:10,3", "DA:11,1", "LF:1", "LH:1", "FNF:1", "FNH:1"
)
failures = checker.strict_coverage_failures(lf_fewer_than_da)
assert any("coverage line totals are inconsistent" in failure for failure in failures)

duplicate_da = report(
    "SF:src/lib.rs", "DA:10,3", "DA:10,1", "FNF:1", "FNH:1"
)
failures = checker.strict_coverage_failures(duplicate_da)
assert any("coverage line data is duplicated" in failure for failure in failures)

missing_da = report("SF:src/lib.rs", "FNF:1", "FNH:1")
failures = checker.strict_coverage_failures(missing_da)
assert any("coverage file has no line data" in failure for failure in failures)

zero_da = report("SF:src/lib.rs", "DA:10,0", "FNF:1", "FNH:1")
failures = checker.strict_coverage_failures(zero_da)
assert any("coverage lines must be 100%" in failure for failure in failures)

malformed_da = report("SF:src/lib.rs", "DA:not-a-line", "FNF:1", "FNH:1")
failures = checker.strict_coverage_failures(malformed_da)
assert any("coverage line data is malformed" in failure for failure in failures)

checksum_da = report("SF:src/lib.rs", "DA:10,3,checksum", "LF:1", "LH:1", "FNF:1", "FNH:1")
assert checker.strict_coverage_failures(checksum_da) == []

bad_function = report("SF:src/lib.rs", "DA:10,1", "FNF:2", "FNH:1")
failures = checker.strict_coverage_failures(bad_function)
assert any("coverage functions must be 100%" in failure for failure in failures)

assert checker.strict_coverage_failures("") == ["coverage report has no source files"]

duplicate_source = (
    report("SF:src/lib.rs", "DA:10,1", "LF:1", "LH:1", "FNF:1", "FNH:1")
    + report("SF:src/lib.rs", "DA:11,1", "LF:1", "LH:1", "FNF:1", "FNH:1")
)
failures = checker.strict_coverage_failures(duplicate_source)
assert any("coverage source file is duplicated" in failure for failure in failures)

unclosed_record = "SF:src/lib.rs\nDA:10,1\nLF:1\nLH:1\nFNF:1\nFNH:1\n"
failures = checker.strict_coverage_failures(unclosed_record)
assert any("coverage record is missing end_of_record" in failure for failure in failures)

outside_da = "DA:10,1\n"
failures = checker.strict_coverage_failures(outside_da)
assert any("coverage record appears outside a source record" in failure for failure in failures)

multiple_end_records = complete + "end_of_record\n"
failures = checker.strict_coverage_failures(multiple_end_records)
assert any("coverage end_of_record has no open source record" in failure for failure in failures)

unknown_record = report("SF:src/lib.rs", "DA:10,1", "ZZ:unknown", "LF:1", "LH:1", "FNF:1", "FNH:1")
failures = checker.strict_coverage_failures(unknown_record)
assert any("coverage record is unknown" in failure for failure in failures)

empty_source = report("SF:", "DA:10,1", "LF:1", "LH:1", "FNF:1", "FNH:1")
failures = checker.strict_coverage_failures(empty_source)
assert any("coverage source file is missing" in failure for failure in failures)

print("strict LCOV LF/LH regression tests passed")
