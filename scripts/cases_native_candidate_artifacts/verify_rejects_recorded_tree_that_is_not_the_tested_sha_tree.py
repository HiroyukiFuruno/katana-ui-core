from __future__ import annotations
import hashlib
import json
import zipfile
import os
from .context import MODULE, REPO


class VerifyRejectsRecordedTreeThatIsNotTheTestedShaTreeMethods:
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
