#!/usr/bin/env python3
"""Contract tests for reusable native release-binary candidate artifacts."""

from __future__ import annotations

import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile
import os


ROOT = Path(__file__).resolve().parent
REPO = ROOT.parent
MODULE_PATH = ROOT / "release" / "native_candidate_artifacts.py"
SPEC = importlib.util.spec_from_file_location("native_candidate_artifacts", MODULE_PATH)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class NativeCandidateArtifactTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.git("init", "-q")
        self.git("config", "user.name", "fixture")
        self.git("config", "user.email", "fixture@example.invalid")
        (self.repo / "docs").mkdir()
        (self.repo / "docs/native-ime-evidence.md").write_text("native evidence\n", encoding="utf-8")
        (self.repo / "Cargo.toml").write_text('[workspace.package]\nversion = "0.7.2"\n', encoding="utf-8")
        (self.repo / "Cargo.lock").write_text("lock-v1\n", encoding="utf-8")
        self.git("add", ".")
        self.git("-c", "commit.gpgsign=false", "commit", "-qm", "base")
        self.tested_sha = self.git("rev-parse", "HEAD")
        self.binaries = self.root / "binaries"
        self.binaries.mkdir()
        for name in MODULE.BINARY_NAMES:
            (self.binaries / name).write_bytes((name + " bytes").encode())
        self.candidate = self.root / "candidate"
        self.metadata = MODULE.CandidateMetadata(
            repository="owner/repo",
            pr_number=17,
            pr_head_sha=self.tested_sha,
            tested_sha=self.tested_sha,
            run_id="123",
            runner="ubuntu-24.04",
            image_os="ubuntu24",
            image_version="20261129.1",
            target_triple="x86_64-unknown-linux-gnu",
            rustc_version="rustc 1.99.0 (fixture)",
            cargo_version="cargo 1.99.0 (fixture)",
        )
        MODULE.create_candidate(self.repo, self.binaries, self.candidate, self.metadata)

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def git(self, *arguments: str) -> str:
        return subprocess.run(["git", *arguments], cwd=self.repo, check=True, capture_output=True, text=True).stdout.strip()

    def trusted_run(self) -> dict[str, object]:
        return {
            "id": 123,
            "event": "pull_request",
            "status": "completed",
            "conclusion": "success",
            "head_sha": self.tested_sha,
            "head_branch": "release/v0.7.2",
            "path": ".github/workflows/release-preflight.yml",
            "repository": {"full_name": "owner/repo"},
            "pull_requests": [],
        }

    def trusted_pull_request(self) -> dict[str, object]:
        return {
            "number": 17,
            "merged": True,
            "merge_commit_sha": self.tested_sha,
            "base": {"ref": "master"},
            "head": {"sha": self.tested_sha, "ref": "release/v0.7.2", "repo": {"full_name": "owner/repo"}},
        }

    @staticmethod
    def successful_jobs() -> dict[str, object]:
        return {"jobs": [
            {"name": f"Native tools candidate ({runner})", "status": "completed", "conclusion": "success"}
            for runner in MODULE.REQUIRED_RUNNERS
        ]}

    def api(self, run: dict[str, object] | None = None, jobs: dict[str, object] | None = None, pull_request: dict[str, object] | None = None):
        def request(endpoint: str, _repo: Path) -> dict[str, object]:
            if endpoint.endswith("/jobs?per_page=100"):
                return jobs if jobs is not None else self.successful_jobs()
            if endpoint.endswith("/pulls/17"):
                return pull_request if pull_request is not None else self.trusted_pull_request()
            return run if run is not None else self.trusted_run()
        return request

    def verify(self) -> dict[str, object]:
        return MODULE.verify_candidate(
            self.repo, self.candidate, self.tested_sha, "owner/repo", 17,
            github_request=self.api(),
        )

    def test_create_binds_release_binaries_and_immutable_input_tree(self) -> None:
        manifest = json.loads((self.candidate / MODULE.MANIFEST_NAME).read_text(encoding="utf-8"))
        self.assertEqual(manifest["tested_sha"], self.tested_sha)
        self.assertEqual(manifest["tested_tree"], self.git("rev-parse", f"{self.tested_sha}^{{tree}}"))
        self.assertEqual(manifest["version"], "0.7.2")
        self.assertEqual(manifest["target_triple"], "x86_64-unknown-linux-gnu")
        self.assertEqual(set(manifest["binary_sha256"]), set(MODULE.BINARY_NAMES))
        for name in MODULE.BINARY_NAMES:
            self.assertEqual(hashlib.sha256((self.candidate / name).read_bytes()).hexdigest(), manifest["binary_sha256"][name])

    def test_verify_requires_exact_run_jobs_tree_metadata_and_binary_hashes(self) -> None:
        verified = self.verify()
        self.assertEqual(verified["version"], "0.7.2")
        self.assertEqual(verified["tested_sha"], self.tested_sha)

    def test_verify_rejects_tampered_binary(self) -> None:
        (self.candidate / MODULE.BINARY_NAMES[0]).write_bytes(b"tampered")
        with self.assertRaisesRegex(ValueError, "binary SHA-256"):
            self.verify()

    def test_verify_rejects_different_postmerge_tree(self) -> None:
        (self.repo / "Cargo.lock").write_text("lock-v2\n", encoding="utf-8")
        self.git("add", "Cargo.lock")
        self.git("-c", "commit.gpgsign=false", "commit", "-qm", "changed merge")
        merge_sha = self.git("rev-parse", "HEAD")
        pull_request = self.trusted_pull_request()
        pull_request["merge_commit_sha"] = merge_sha
        with self.assertRaisesRegex(ValueError, "merge tree"):
            MODULE.verify_candidate(self.repo, self.candidate, merge_sha, "owner/repo", 17, github_request=self.api(pull_request=pull_request))

    def test_verify_rejects_wrong_run_and_missing_matrix_job(self) -> None:
        bad_run = self.trusted_run()
        bad_run["head_sha"] = "a" * 40
        with self.assertRaisesRegex(ValueError, "head SHA"):
            MODULE.verify_candidate(self.repo, self.candidate, self.tested_sha, "owner/repo", 17, github_request=self.api(run=bad_run))
        incomplete_jobs = {"jobs": self.successful_jobs()["jobs"][:-1]}
        with self.assertRaisesRegex(ValueError, "required candidate job"):
            MODULE.verify_candidate(self.repo, self.candidate, self.tested_sha, "owner/repo", 17, github_request=self.api(jobs=incomplete_jobs))

    def test_verify_uses_pull_api_when_actions_run_omits_pr_associations(self) -> None:
        bad_pr = self.trusted_pull_request()
        bad_pr["head"]["sha"] = "c" * 40
        with self.assertRaisesRegex(ValueError, "merged pull request"):
            MODULE.verify_candidate(self.repo, self.candidate, self.tested_sha, "owner/repo", 17, github_request=self.api(pull_request=bad_pr))

    def test_verify_rejects_recorded_tree_that_is_not_the_tested_sha_tree(self) -> None:
        (self.repo / "unrelated.txt").write_text("different tested revision\n", encoding="utf-8")
        self.git("add", "unrelated.txt")
        self.git("-c", "commit.gpgsign=false", "commit", "-qm", "different tested revision")
        path = self.candidate / MODULE.MANIFEST_NAME
        manifest = json.loads(path.read_text(encoding="utf-8"))
        different_sha = self.git("rev-parse", "HEAD")
        manifest["tested_sha"] = different_sha
        manifest["pr_head_sha"] = different_sha
        path.write_text(json.dumps(manifest), encoding="utf-8")
        run = self.trusted_run()
        run["head_sha"] = different_sha
        pull_request = self.trusted_pull_request()
        pull_request["head"]["sha"] = different_sha
        with self.assertRaisesRegex(ValueError, "tested SHA tree"):
            MODULE.verify_candidate(self.repo, self.candidate, self.tested_sha, "owner/repo", 17, github_request=self.api(run=run, pull_request=pull_request))

    def test_verify_rejects_runner_target_mismatch_and_run_pr_branch_mismatch(self) -> None:
        path = self.candidate / MODULE.MANIFEST_NAME
        manifest = json.loads(path.read_text(encoding="utf-8"))
        manifest["runner"] = "windows-latest"
        path.write_text(json.dumps(manifest), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "runner OS"):
            self.verify()

        manifest["runner"] = "ubuntu-24.04"
        path.write_text(json.dumps(manifest), encoding="utf-8")
        bad_run = self.trusted_run()
        bad_run["head_branch"] = "release/v0.7.1"
        with self.assertRaisesRegex(ValueError, "merged pull request"):
            MODULE.verify_candidate(self.repo, self.candidate, self.tested_sha, "owner/repo", 17, github_request=self.api(run=bad_run))

    def test_create_rejects_runner_target_os_mismatch(self) -> None:
        wrong_os = MODULE.CandidateMetadata(**{**self.metadata.__dict__, "runner": "windows-latest"})
        with self.assertRaisesRegex(ValueError, "runner OS"):
            MODULE.create_candidate(self.repo, self.binaries, self.root / "wrong-os", wrong_os)

    def test_verify_rejects_removed_toolchain_identity(self) -> None:
        path = self.candidate / MODULE.MANIFEST_NAME
        manifest = json.loads(path.read_text(encoding="utf-8"))
        del manifest["rustc_version"]
        path.write_text(json.dumps(manifest), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "rustc_version"):
            self.verify()

    def test_repackage_sets_merge_revision_and_preserves_build_provenance(self) -> None:
        verified = self.verify()
        output = self.root / "release-assets"
        merge_sha = "b" * 40
        archive = MODULE.repackage_candidate(self.repo, self.candidate, output, merge_sha, verified)
        with zipfile.ZipFile(archive) as package:
            manifest = json.loads(package.read("manifest.json"))
            self.assertEqual(manifest["revision"], merge_sha)
            self.assertEqual(manifest["build_provenance"]["tested_sha"], self.tested_sha)
            self.assertEqual(manifest["build_provenance"]["run_id"], "123")
            self.assertEqual(manifest["binary_sha256"][MODULE.BINARY_NAMES[0]], hashlib.sha256(package.read(MODULE.BINARY_NAMES[0])).hexdigest())

    def test_repackage_restores_unix_execute_bits_after_artifact_download(self) -> None:
        verified = self.verify()
        for name in MODULE.BINARY_NAMES:
            os.chmod(self.candidate / name, 0o644)
        archive = MODULE.repackage_candidate(self.repo, self.candidate, self.root / "release-assets", "b" * 40, verified)
        with zipfile.ZipFile(archive) as package:
            for name in MODULE.BINARY_NAMES:
                self.assertEqual((package.getinfo(name).external_attr >> 16) & 0o777, 0o755)

    def test_workflows_build_candidates_in_pr_and_repackage_before_existing_archive_validation(self) -> None:
        preflight = (REPO / ".github/workflows/release-preflight.yml").read_text(encoding="utf-8")
        release = (REPO / ".github/workflows/release.yml").read_text(encoding="utf-8")
        self.assertIn("native-tools-candidate:", preflight)
        self.assertIn("name: Native tools candidate (${{ matrix.os }})", preflight)
        self.assertIn("startsWith(github.head_ref, 'release/v')", preflight)
        self.assertIn("native_candidate_artifacts.py create", preflight)
        self.assertIn("native-ime-candidate-${{ matrix.os }}", preflight)
        self.assertIn("native_candidate_artifacts.py repackage", release)
        self.assertIn("gh run download \"${run_id}\"", release)
        self.assertIn("verify-native-ime-archives.py", release)
        self.assertNotIn("  native-tools:\n", release)


if __name__ == "__main__":
    unittest.main()
