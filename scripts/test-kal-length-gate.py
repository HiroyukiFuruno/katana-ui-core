#!/usr/bin/env python3
"""公開KALとKUCの式macroガードを通常のast-lint経路で回帰確認する。"""
import importlib.util
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def check_fixture(source):
    with tempfile.TemporaryDirectory(prefix="kal-length-regression-") as directory:
        root = Path(directory)
        (root / "crates").mkdir()
        (root / "kal.json").write_text((ROOT / "kal.json").read_text())
        (root / "crates/fixture.rs").write_text(source)
        return subprocess.run(["kal", "check"], cwd=root, text=True, capture_output=True)


def main():
    short = check_fixture("fn small() { let _value = (); }\n")
    assert short.returncode == 0, short.stdout + short.stderr
    prelude = "#[cfg(test)]\nmod tests;\n\n"
    for count in (70, 210, 330):
        body = "\n".join(f"    let _step_{index} = ();" for index in range(count))
        result = check_fixture(prelude + "fn runtime_after_external_tests() {\n" + body + "\n}\n")
        output = result.stdout + result.stderr
        assert result.returncode != 0 and "function-length" in output and "runtime_after_external_tests" in output, output
        if count > 200: assert "file-length" in output, output
    spec = importlib.util.spec_from_file_location("runtime_macro_guard", ROOT / "scripts/assert-runtime-macro-length.py")
    guard = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(guard)
    arms = "\n".join(f"        _step_{index} => ()," for index in range(70))
    hidden = "macro_rules! dispatch { ($value:expr) => {{ match $value {\n" + arms + "\n} }}; }"
    assert guard.violations(hidden, 50), "large runtime macro must fail"
    assert not guard.violations('macro_rules! label { () => { "match {" }; }', 50)
    assert not guard.violations('macro_rules! small { ($x:expr) => {{ match $x { _ => () } }}; }', 50)
    print("KAL external-test-module length and runtime-macro regressions passed")


if __name__ == "__main__":
    main()
