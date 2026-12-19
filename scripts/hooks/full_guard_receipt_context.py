from __future__ import annotations
import re


SCHEMA_VERSION = 1
MAX_AGE_SECONDS = 15 * 60
SCOPE = "full"
COMMAND = ("just", "kuc-guardrails")
TREE = re.compile(r"^[0-9a-f]{40,64}$")
RECEIPT_IGNORED_ENVIRONMENT = frozenset({"KUC_GUARDRAILS_SCOPE", "KUC_HOOK_TRACE", "KUC_PUSH_CONFIRMED"})
ENVIRONMENT_EXACT_NAMES = frozenset(
    {
        "AR", "BINDGEN_EXTRA_CLANG_ARGS", "CC", "CFLAGS", "CI", "CPPFLAGS", "CPATH", "CXX", "CXXFLAGS",
        "HOME", "INCLUDE", "LANG", "LDFLAGS", "LIB", "LIBRARY_PATH", "MACOSX_DEPLOYMENT_TARGET", "MAKEFLAGS", "NM",
        "PATH", "PYENV_VERSION", "RANLIB", "SDKROOT", "STRIP", "TZ", "VIRTUAL_ENV",
    }
)
ENVIRONMENT_PREFIXES = (
    "AR_", "CARGO_", "CC_", "CMAKE_", "CXX_", "DYLD_", "LD_", "LLVM_", "PKG_CONFIG_", "PYTHON",
    "RANLIB_", "RUST", "KUC_", "LC_",
)
