import os
import shutil
import tempfile
from unittest.mock import patch
from pathlib import Path
from contextlib import contextmanager
from .context import LOCAL_CONTEXT, LOCAL_ENVIRONMENT, state


def d(c): return c * 64


def configuration_results(exit_code=0):
    return [
        {"name": name, "command": ["python3", *arguments], "exit_code": exit_code}
        for name, arguments in state.CONFIGURATION_PIPELINE
    ]


def documentation_results(exit_code=0):
    return [
        {"name": name, "command": ["python3", *arguments], "exit_code": exit_code}
        for name, arguments in state.DOCUMENTATION_PIPELINE
    ]


def receipt(manifest, env=LOCAL_ENVIRONMENT, context=LOCAL_CONTEXT):
    return {"schema_version": state.SCHEMA_VERSION, "tracked_input_manifest": manifest, "product_digest": state.product_digest_from_manifest(manifest), "configuration_digest": state.configuration_digest_from_manifest(manifest), "documentation_digest": state.documentation_digest_from_manifest(manifest), "documentation_targets": [name for name, _ in state.DOCUMENTATION_PIPELINE], "documentation_results": documentation_results(), "verification_mode": "full", "environment_digest": env, "local_context": context}


def scoped_results(targets, exit_code=0):
    return [{"name": f"scoped:{target}", "command": ["python3", target], "exit_code": exit_code} for target in targets]


@contextmanager
def tool_identities():
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        actual_rtk = shutil.which("rtk")
        for tool in ("rtk", "just"):
            suffix = ".cmd" if os.name == "nt" else ""
            path = root / f"{tool}{suffix}"
            script = "@echo off\r\nexit /b 0\r\n" if suffix else "#!/bin/sh\nexit 0\n"
            path.write_text(script, encoding="utf-8")
            if not suffix:
                path.chmod(0o755)
        path_entries = os.environ["PATH"].split(os.pathsep)
        if actual_rtk:
            actual_parent = Path(actual_rtk).parent.resolve()
            path_entries = [entry for entry in path_entries if Path(entry).resolve() != actual_parent]
        environment = {"PATH": f"{root}{os.pathsep}{os.pathsep.join(path_entries)}"}
        if os.name == "nt":
            environment["PATHEXT"] = ".COM;.EXE;.BAT;.CMD"
        with patch.dict(os.environ, environment, clear=False):
            yield root
