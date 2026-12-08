#!/usr/bin/env python3
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).with_name("docs_scope.py").resolve()
# Fixture Git commands must never reuse the enclosing commit hook's Git directory.
ENV = os.environ.copy()
for key in subprocess.check_output(["git", "rev-parse", "--local-env-vars"], text=True).splitlines():
    ENV.pop(key, None)


class DocumentationScopeTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name)
        self.git("init", "-b", "master", "-q")
        self.git("config", "user.name", "test")
        self.git("config", "user.email", "test@example.invalid")
        self.write("README.md", "# Header\n[Local](LICENSE)\n")
        self.write("LICENSE", "License\n")
        self.write("source.rs", "source\n")
        self.git("add", ".")
        self.git("commit", "-qm", "initial")
        self.base = self.git("rev-parse", "HEAD")
        self.git("update-ref", "refs/remotes/origin/master", self.base)
        self.git("symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/master")

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.repo, env=ENV, text=True).strip()

    def write(self, relative, text):
        path = self.repo / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def run_scope(self, *args, input=None):
        return subprocess.run([sys.executable, str(SCRIPT), *args], cwd=self.repo, env=ENV, input=input, text=True, capture_output=True)

    def classify(self, *args, input=None):
        result = self.run_scope("classify", *args, input=input)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.strip()

    def test_staged_and_exact_content(self):
        self.write("README.md", "# changed\n[good](LICENSE)\n")
        self.git("add", "README.md")
        self.write("README.md", "# dirty\n[bad](MISSING)\n")
        self.assertEqual(self.classify("--staged"), "documentation")
        self.assertEqual(self.run_scope("validate", "--staged").returncode, 0)
        self.git("add", "README.md")
        self.assertNotEqual(self.run_scope("validate", "--staged").returncode, 0)

    def test_mixed_and_tooling(self):
        for name in ["source.rs", ".githooks/pre-commit", "docs/release.md", "openspec/config.yaml", "Cargo.lock"]:
            with self.subTest(path=name):
                self.git("reset", "--hard", self.base)
                self.write("README.md", "# changed\n")
                self.write(name, "changed\n")
                self.git("add", "-A")
                self.assertEqual(self.classify("--staged"), "full")

    def test_vetted_prose_rules_and_local_links(self):
        for name in ("docs/guide.md", "AGENTS.md", "openspec/changes/example/tasks.md", "openspec/specs/example/spec.md"):
            with self.subTest(path=name):
                self.git("reset", "--hard", self.base)
                self.write(name, "# Documentation\n")
                self.git("add", "-A")
                self.assertEqual(self.classify("--staged"), "documentation")
                self.assertEqual(self.run_scope("validate", "--staged").returncode, 0)
        self.git("reset", "--hard", self.base)
        self.write("docs/guide.md", "[License](../LICENSE)\n")
        self.git("add", "-A")
        self.assertEqual(self.run_scope("validate", "--staged").returncode, 0)
        self.write("docs/guide.md", "[Outside](../../LICENSE)\n")
        self.git("add", "-A")
        self.assertNotEqual(self.run_scope("validate", "--staged").returncode, 0)
        self.git("reset", "--hard", self.base)
        self.write("README.md", "[Official](https://katana-series.katana-projects.org/series/ui-core/)\n")
        self.git("add", "-A")
        self.assertEqual(self.run_scope("validate", "--staged").returncode, 0)
        self.write("README.md", "External consumer katana-chat-ui\n")
        self.git("add", "-A")
        self.assertNotEqual(self.run_scope("validate", "--staged").returncode, 0)

    def test_deletion_rename_mode_and_empty(self):
        self.assertEqual(self.classify("--staged"), "full")
        self.git("rm", "README.md")
        self.assertEqual(self.classify("--staged"), "full")
        self.git("reset", "--hard", self.base)
        self.git("mv", "README.md", "README.ja.md")
        self.assertEqual(self.classify("--staged"), "full")
        self.git("reset", "--hard", self.base)
        self.git("update-index", "--chmod=+x", "README.md")
        self.assertEqual(self.classify("--staged"), "full")

    def test_complete_push_ranges(self):
        self.write("README.md", "# doc update\n")
        self.git("add", ".")
        self.git("commit", "-qm", "doc")
        head = self.git("rev-parse", "HEAD")
        line = f"refs/heads/docs {head} refs/heads/docs {'0'*40}\n"
        self.assertEqual(self.classify("--push", input=line), "documentation")
        self.assertEqual(self.run_scope("validate", "--push", input=line).returncode, 0)
        self.assertEqual(self.classify("--push", input=line+"bad\n"), "full")
        self.write("source.rs", "changed\n")
        self.git("add", ".")
        self.git("commit", "-qm", "source")
        self.git("revert", "--no-edit", "HEAD")
        head = self.git("rev-parse", "HEAD")
        self.assertEqual(self.classify("--push", input=f"HEAD {head} refs/heads/docs {'0'*40}\n"), "full")

if __name__ == "__main__":
    unittest.main()
