from pathlib import Path
from .coverage_fixture import write_coverage_fixture


def write_justfile_test_scope_self_test_file(
    root: Path,
    use_scoped_packages: bool,
    use_legacy_image_id: bool = False,
) -> None:
    root.mkdir(parents=True, exist_ok=True)
    scoped_packages = (
        'KUC_WORKSPACE_PACKAGES := "-p katana-ui-core -p katana-ui-core-storybook -p kuc-consumer-app"\n'
        "\n"
        "unit-test:\n"
        "    {{CARGO}} test {{KUC_WORKSPACE_PACKAGES}} --all-targets --all-features --locked\n"
        "\n"
        "egui-adapter-lint:\n"
        "    {{CARGO}} clippy -p katana-ui-core --all-targets --all-features --locked -- -D warnings\n"
        "\n"
        "egui-adapter-contract: fmt-check ast-lint egui-adapter-lint\n"
        "\n"
        "coverage: fmt-check ast-lint\n"
        "    just coverage-container\n"
        "\n"
        "coverage-iterate: fmt-check ast-lint\n"
        "    just coverage-container-iterate\n"
        "\n"
        "coverage-adapter-supplement test_target test_filter: fmt-check ast-lint\n"
        "    KUC_COVERAGE_SUPPLEMENT_TARGET={{quote(test_target)}} KUC_COVERAGE_SUPPLEMENT_FILTER={{quote(test_filter)}} just coverage-container-adapter-supplement\n"
        "\n"
        "coverage-linux:\n"
        '    {{CARGO_GUARD}} try-run -- env CARGO="{{CARGO_TOOL}}" bash scripts/run-strict-coverage.sh\n'
        "\n"
        "coverage-linux-iterate:\n"
        '    {{CARGO_GUARD}} try-run -- env KUC_COVERAGE_REUSE=1 CARGO="{{CARGO_TOOL}}" bash scripts/run-strict-coverage.sh\n'
        "\n"
        "coverage-linux-adapter-supplement test_target test_filter:\n"
        '    {{CARGO_GUARD}} try-run -- env KUC_COVERAGE_SUPPLEMENT_TARGET={{quote(test_target)}} KUC_COVERAGE_SUPPLEMENT_FILTER={{quote(test_filter)}} KUC_COVERAGE_REUSE=1 CARGO="{{CARGO_TOOL}}" bash scripts/run-strict-coverage.sh\n'
        "\n"
        "coverage-container-adapter-supplement:\n"
        "    just _coverage-container-run 1\n"
        "\n"
        "_coverage-container-run reuse:\n"
        '    {{CARGO_GUARD}} try-run -- bash scripts/coverage/build-and-run.sh "{{COVERAGE_IMAGE}}" "{{REPO_ROOT}}" "{{COVERAGE_BUILD_JOBS}}" "{{COVERAGE_TEST_THREADS}}" "{{reuse}}"\n'
        "\n"
        "cargo-test:\n"
        "    {{CARGO}} test {{KUC_WORKSPACE_PACKAGES}} --all-targets --locked\n"
        "\n"
        "check: fmt-check ast-lint check-types lint unit-test\n"
        "    python3 scripts/assert-strict-coverage-json.py --self-test\n"
        "    python3 scripts/assert-strict-coverage-lcov.py --self-test\n"
        "    python3 scripts/coverage/image-runtime-id.py --self-test\n"
        "    python3 scripts/coverage/run-test-binaries.py --self-test\n"
        "    python3 scripts/test_coverage_ci_storage.py\n"
        "\n"
        "release-check: release-target-check fmt-check ast-lint release-readiness-check release-verify\n"
        "\n"
        "release-local-cleanup:\n"
        "    python3 scripts/release/cleanup-release-branches.py --version \"{{VERSION}}\" --repo \"{{RELEASE_REPO}}\"\n"
    )
    dependency_wide = (
        "unit-test:\n"
        "    {{CARGO}} test --workspace --all-targets --all-features --locked\n"
        "\n"
        "coverage:\n"
        "    {{CARGO}} llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines {{COVERAGE_MIN_LINES}}\n"
        "\n"
        "cargo-test:\n"
        "    RUSTFLAGS=\"-D warnings\" cargo test --workspace --all-targets\n"
    )
    source = scoped_packages if use_scoped_packages else dependency_wide
    (root / "Justfile").write_text(source, encoding="utf-8")
    scripts = root / "scripts"
    scripts.mkdir(parents=True, exist_ok=True)
    coverage_dir = scripts / "coverage"
    coverage_dir.mkdir(parents=True, exist_ok=True)
    if use_legacy_image_id:
        identity_command = (
            'coverage_image_id="$(docker image inspect "${coverage_image}" | '
            "python3 -c 'import json, sys; image=json.load(sys.stdin)[0]; "
            'print(image["Id"])\')"\n'
        )
    else:
        identity_command = (
            'coverage_image_id="$(docker image inspect "${coverage_image}" | '
            'python3 scripts/coverage/image-runtime-id.py)"\n'
        )
    (coverage_dir / "run-container.sh").write_text(
        "#!/usr/bin/env bash\n"
        "set -euo pipefail\n"
        'coverage_image="image"\n'
        'coverage_test_threads="auto"\n'
        'KUC_COVERAGE_HOST_TARGET_DIR="/tmp/kuc-coverage"\n'
        'coverage_target_mount="${KUC_COVERAGE_HOST_TARGET_DIR}:/tmp/kuc-target"\n'
        'if [[ "${coverage_test_threads}" != "auto" && ! "${coverage_test_threads}" =~ ^[1-9][0-9]*$ ]]; then exit 1; fi\n'
        f"{identity_command}"
        'if [[ ! "${coverage_image_id}" =~ ^runtime-v1:sha256:[0-9a-f]{64}$ ]]; then exit 1; fi\n'
        "docker run --rm --env KUC_COVERAGE_RUNTIME=container "
        '--env KUC_COVERAGE_IMAGE_ID="${coverage_image_id}" '
        "--env KUC_COVERAGE_SUPPLEMENT_TARGET --env KUC_COVERAGE_SUPPLEMENT_FILTER image\n",
        encoding="utf-8",
    )
    (coverage_dir / "image-runtime-id.py").write_text(
        'RUNTIME_PREFIX = "runtime-v1:sha256:"\n'
        'REQUIRED_IMAGE_FIELDS = ("Architecture", "Os", "RootFS", "Config")\n'
        "def runtime_payload(inspect_payload: object):\n    pass\n"
        "def runtime_identity(inspect_payload: object):\n    pass\n"
        "def self_test():\n"
        "    messages = (\n"
        '        "volatile manifest metadata changed runtime identity",\n'
        '        "RootFS change did not change runtime identity",\n'
        '        "Config change did not change runtime identity",\n'
        '        "docker inspect must return exactly one image",\n'
        "    )\n",
        encoding="utf-8",
    )
    (coverage_dir / "run-in-container.sh").write_text(
        '#!/usr/bin/env bash\nif [[ "${KUC_COVERAGE_RUNTIME:-}" != "container" ]]; then exit 1; fi\n'
        'if [[ ! "${KUC_COVERAGE_IMAGE_ID:-}" =~ ^runtime-v1:sha256:[0-9a-f]{64}$ ]]; then\n'
        '  echo "container coverage requires a validated runtime image identity"\n'
        "  exit 1\nfi\n",
        encoding="utf-8",
    )
    write_coverage_fixture(scripts)
