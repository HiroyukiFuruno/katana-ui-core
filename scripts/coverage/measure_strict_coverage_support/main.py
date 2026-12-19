from __future__ import annotations
from pathlib import Path
import json
import shutil
import subprocess
import sys
from .container_environment import write_json
from .json_totals_diagnostics import compare, stdout_summary
from .measure_error import MeasureError, command, parse_args, runner_capacity, settings
from .require_fixed_resources import (
    fixed_snapshot,
    image_identity,
    registry_offline_validation_log,
    require_empty,
    seed_registry,
)
from .run_setting import run_setting


def main() -> int:
    args = parse_args()
    root: Path | None = None
    report: dict[str, object] = {
        "schema": "kuc-v072-strict-coverage-measure-v2",
        "source_sha": args.source_sha,
        "results": [],
        "registry_offline_validation_log": None,
        "comparison": {"state": "not_started"},
    }
    try:
        if sys.platform != "linux":
            raise MeasureError("run this measurement on Linux so container cgroup-v2 metrics are comparable")
        if shutil.which("docker") is None:
            raise MeasureError("Docker is required")
        capacity = runner_capacity()
        source_repo = args.source_repo.resolve()
        root = require_empty(args.work_root, "--work-root")
        # seed 検証の失敗時も comparison.json から診断ログへ辿れるようにする。
        report["registry_offline_validation_log"] = str(registry_offline_validation_log(root))
        source = fixed_snapshot(source_repo, args.source_sha, root / "source")
        image = f"kuc-v072-strict-coverage-{args.source_sha[:12]}"
        command(["docker", "build", "--tag", image, "--file", str(source / "scripts/coverage/Dockerfile"), str(source / "scripts/coverage")])
        image_id = image_identity(image, source)
        values = settings(args.settings)
        seed, seed_identity = seed_registry(source, image, root)
        try:
            # Default is one baseline/candidate pair; repeats cross order only when requested.
            order = values if args.replicates == 1 else values + list(reversed(values))
            results = [
                run_setting(source, args.source_sha, image, image_id, root, args.build_jobs, value, index, seed, seed_identity)
                for index, value in enumerate(order, start=1)
            ]
        finally:
            subprocess.run(["docker", "volume", "rm", "-f", seed], text=True, capture_output=True)
        report.update({
            "docker_image": image,
            "docker_image_identity": image_id,
            "build_jobs": args.build_jobs,
            "runner_capacity": capacity,
            "registry_seed_identity": seed_identity,
            "schedule": order,
            "results": results,
            "comparison": {"state": "pending"},
        })
        # Persist all run evidence before evaluating equivalence, including failures.
        write_json(root / "comparison.json", report)
        try:
            report["comparison"] = {"state": "passed", "diagnostics": compare(results, values, args.replicates)}
        except MeasureError as error:
            report["comparison"] = {"state": "failed", "error": str(error)}
            write_json(root / "comparison.json", report)
            raise
        write_json(root / "comparison.json", report)
        print(json.dumps(stdout_summary(report), sort_keys=True))
        return 0
    except (MeasureError, OSError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        if root is not None:
            report["comparison"] = {"state": "failed", "error": str(error)}
            write_json(root / "comparison.json", report)
        print(f"strict coverage measurement refused: {error}", file=sys.stderr)
        return 2
