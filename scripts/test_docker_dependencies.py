"""レジストリ依存の選別と coverage ラッパーへの委譲を確認する。"""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

SCRIPTS = Path(__file__).resolve().parent / "coverage"


class DockerDependencies(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        for name in ("rustc", "sccache"):
            binary = self.root / name
            binary.write_text('#!/bin/sh\necho "${0##*/}"\nprintf "%s\\n" "$@"\n')
            binary.chmod(0o755)
        self.env = {
            "PATH": str(self.root) + os.pathsep + os.defpath,
            "CARGO_HOME": "/cargo",
            "CARGO_MANIFEST_DIR": "/cargo/registry/src/index.crates.io-123/serde-1",
        }

    def run_case(self, expected, *extra, kind="lib", **env):
        args = ["--crate-name", "serde", "--crate-type", kind, *extra]
        process = subprocess.run(
            [str(SCRIPTS / "registry-rustc.sh"), "rustc", *args],
            env={**self.env, **env}, capture_output=True, check=True, text=True,
        )
        prefix = ["rustc"] if expected == "rustc" else [expected, "rustc"]
        self.assertEqual(process.stdout.splitlines(), prefix + args)

    def test_registry(self):
        self.run_case("sccache")
        self.run_case("sccache", kind="rlib")
        self.run_case("rustc", kind="proc-macro")
        self.run_case("rustc", kind="bin")
        self.run_case("rustc", CARGO_PRIMARY_PACKAGE="1")
        self.run_case("rustc", CARGO_MANIFEST_DIR="/source/crates/my-crate")
        self.run_case("rustc", CARGO_MANIFEST_DIR="/cargo/git/checkouts/project")
        self.run_case("rustc", "-Cincremental=/tmp/work")
        self.run_case("rustc", "-C", "instrument-coverage")
        self.run_case("rustc", "-C", "incremental=/tmp/work")
        self.run_case("rustc", "-C", "instrument-coverage", "--cfg=coverage")

    def test_existing_wrapper_preserved(self):
        env = {**self.env, "RUSTC_WRAPPER": "custom", "KATANA_DOCKER_CACHE": "1"}
        subprocess.run(["bash", str(SCRIPTS / "with-dependency-cache.sh"),
                        "bash", "-ec", 'test "$RUSTC_WRAPPER" = custom'], env=env, check=True)

    def test_disabled_preserves_exit_status(self):
        result = subprocess.run(
            ["bash", str(SCRIPTS / "with-dependency-cache.sh"), "bash", "-c", "exit 19"],
            env=self.env,
        )
        self.assertEqual(result.returncode, 19)


if __name__ == "__main__":
    unittest.main()
