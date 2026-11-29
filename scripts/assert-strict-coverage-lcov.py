#!/usr/bin/env python3
import sys
from pathlib import Path


def strict_coverage_failures(report: str) -> list[str]:
    return strict_coverage_assessment(report)[0]


def strict_coverage_diagnostics(report: str) -> list[str]:
    return strict_coverage_assessment(report)[1]


def strict_coverage_assessment(report: str) -> tuple[list[str], list[str]]:
    failures: list[str] = []
    diagnostics: list[str] = []
    source_file: str | None = None
    line_counts: list[int] = []
    line_numbers: set[int] = set()
    line_found: int | None = None
    line_hit: int | None = None
    function_found: int | None = None
    function_hit: int | None = None
    record_count = 0
    source_files: set[str] = set()
    record_fields = {
        "FN:", "FNDA:", "FNF:", "FNH:", "FNL:", "FNA:", "BRDA:", "BRF:",
        "BRH:", "MCDC:", "MCDF:", "MCDH:", "DA:", "LF:", "LH:", "VER:",
    }

    def finish_record() -> None:
        nonlocal source_file, line_counts, line_numbers, line_found, line_hit
        nonlocal function_found, function_hit, record_count
        if source_file is None:
            return
        if not line_counts:
            failures.append(f"coverage file has no line data: {source_file}")
        elif any(count == 0 for count in line_counts):
            failures.append(f"coverage lines must be 100%: {source_file}")
        if line_found is None or line_hit is None:
            failures.append(f"coverage file has no line totals: {source_file}")
        elif line_hit > line_found:
            failures.append(
                f"coverage line totals are invalid: {source_file}: "
                f"LH={line_hit} exceeds LF={line_found}"
            )
        elif line_found < len(line_counts):
            failures.append(
                f"coverage line totals are inconsistent: {source_file}: "
                f"LF={line_found}, DA={len(line_counts)}"
            )
        elif line_found != line_hit:
            diagnostics.append(
                f"coverage line totals differ: {source_file}: LF={line_found}, "
                f"LH={line_hit}, difference={line_found - line_hit}"
            )
        if function_found is None or function_hit is None:
            failures.append(f"coverage file has no function totals: {source_file}")
        elif function_found != function_hit:
            failures.append(
                f"coverage functions must be 100%: {source_file}:{function_hit}/{function_found}"
            )
        source_file = None
        line_counts = []
        line_numbers = set()
        line_found = None
        line_hit = None
        function_found = None
        function_hit = None
        record_count += 1

    for raw_line in report.splitlines():
        if not raw_line or raw_line.startswith("#"):
            continue
        if raw_line == "end_of_record":
            if source_file is None:
                failures.append("coverage end_of_record has no open source record")
            else:
                finish_record()
            continue
        if raw_line.startswith("TN:"):
            if source_file is not None:
                failures.append("coverage test name appears inside a source record")
            continue
        if raw_line.startswith("SF:"):
            if source_file is not None:
                failures.append(f"coverage record is missing end_of_record: {source_file}")
                finish_record()
            finish_record()
            source_file = raw_line[3:]
            if not source_file:
                failures.append("coverage source file is missing")
            elif source_file in source_files:
                failures.append(f"coverage source file is duplicated: {source_file}")
            else:
                source_files.add(source_file)
            continue
        if source_file is None:
            failures.append(f"coverage record appears outside a source record: {raw_line}")
            continue
        if not raw_line.startswith(tuple(record_fields)):
            failures.append(f"coverage record is unknown: {raw_line}")
            continue
        if raw_line.startswith("DA:"):
            try:
                fields = raw_line[3:].split(",", 2)
                if len(fields) not in (2, 3) or len(fields) == 3 and not fields[2]:
                    raise ValueError
                line_number, count = fields[:2]
                parsed_line_number = int(line_number)
                line_count = int(count)
                if parsed_line_number <= 0 or line_count < 0:
                    raise ValueError
                if parsed_line_number in line_numbers:
                    failures.append(
                        f"coverage line data is duplicated: {source_file}:{parsed_line_number}"
                    )
                else:
                    line_numbers.add(parsed_line_number)
                line_counts.append(line_count)
            except ValueError:
                failures.append(f"coverage line data is malformed: {source_file}")
        elif raw_line.startswith("LF:"):
            try:
                if line_found is not None:
                    raise ValueError
                parsed_line_found = int(raw_line[3:])
                if parsed_line_found < 0:
                    raise ValueError
                line_found = parsed_line_found
            except ValueError:
                failures.append(f"coverage line totals are malformed: {source_file}")
        elif raw_line.startswith("LH:"):
            try:
                if line_hit is not None:
                    raise ValueError
                parsed_line_hit = int(raw_line[3:])
                if parsed_line_hit < 0:
                    raise ValueError
                line_hit = parsed_line_hit
            except ValueError:
                failures.append(f"coverage line totals are malformed: {source_file}")
        elif raw_line.startswith("FNF:"):
            try:
                if function_found is not None:
                    raise ValueError
                parsed_function_found = int(raw_line[4:])
                if parsed_function_found < 0:
                    raise ValueError
                function_found = parsed_function_found
            except ValueError:
                failures.append(f"coverage function totals are malformed: {source_file}")
        elif raw_line.startswith("FNH:"):
            try:
                if function_hit is not None:
                    raise ValueError
                parsed_function_hit = int(raw_line[4:])
                if parsed_function_hit < 0:
                    raise ValueError
                function_hit = parsed_function_hit
            except ValueError:
                failures.append(f"coverage function totals are malformed: {source_file}")
    if source_file is not None:
        failures.append(f"coverage record is missing end_of_record: {source_file}")
        finish_record()
    if record_count == 0:
        failures.append("coverage report has no source files")
    return failures, diagnostics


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


if __name__ == "__main__":
    raise SystemExit(main())
