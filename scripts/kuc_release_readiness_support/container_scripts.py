import re
from .missing_tokens import path_label


def check_container_scripts(root, failures):
    container_wrapper = root / "scripts" / "coverage" / "run-container.sh"
    if not container_wrapper.exists():
        failures.append(
            f"{path_label(container_wrapper, root)}: coverage container wrapper is missing"
        )
    else:
        wrapper_source = container_wrapper.read_text(encoding="utf-8")
        wrapper_required = (
            "set -euo pipefail",
            'coverage_image_id="$(',
            'docker image inspect "${coverage_image}"',
            "python3 scripts/coverage/image-runtime-id.py",
            '^runtime-v1:sha256:[0-9a-f]{64}$',
            '"${coverage_test_threads}" != "auto"',
            "KUC_COVERAGE_HOST_TARGET_DIR",
            'coverage_target_mount="${KUC_COVERAGE_HOST_TARGET_DIR}:/tmp/kuc-target"',
            "docker run --rm",
            "--env KUC_COVERAGE_RUNTIME=container",
            '--env KUC_COVERAGE_IMAGE_ID="${coverage_image_id}"',
            "--env KUC_COVERAGE_SUPPLEMENT_TARGET",
            "--env KUC_COVERAGE_SUPPLEMENT_FILTER",
        )
        failures.extend(
            f"{path_label(container_wrapper, root)}: coverage wrapper must include `{token}`"
            for token in wrapper_required
            if token not in wrapper_source
        )
        legacy_image_id_patterns = (
            re.compile(r"\[\s*['\"]Id['\"]\s*\]"),
            re.compile(r"\.Id\b"),
            re.compile(r"\bget\(\s*['\"]Id['\"]"),
        )
        if any(pattern.search(wrapper_source) for pattern in legacy_image_id_patterns):
            failures.append(
                f"{path_label(container_wrapper, root)}: coverage wrapper must not use volatile Docker image ID"
            )
        identity_assignment = wrapper_source.find('coverage_image_id="$(')
        image_inspect = wrapper_source.find('docker image inspect "${coverage_image}"')
        identity_checker = wrapper_source.find(
            "python3 scripts/coverage/image-runtime-id.py"
        )
        identity_validation = wrapper_source.find(
            'if [[ ! "${coverage_image_id}" =~ ^runtime-v1:sha256:[0-9a-f]{64}$ ]]'
        )
        container_execution = wrapper_source.find("docker run --rm")
        if not (
            0
            <= identity_assignment
            < image_inspect
            < identity_checker
            < identity_validation
            < container_execution
        ):
            failures.append(
                f"{path_label(container_wrapper, root)}: runtime identity must be checked before container execution"
            )

    image_identity = root / "scripts" / "coverage" / "image-runtime-id.py"
    if not image_identity.exists():
        failures.append(
            f"{path_label(image_identity, root)}: coverage image runtime identity checker is missing"
        )
    else:
        identity_source = image_identity.read_text(encoding="utf-8")
        identity_required = (
            'RUNTIME_PREFIX = "runtime-v1:sha256:"',
            'REQUIRED_IMAGE_FIELDS = ("Architecture", "Os", "RootFS", "Config")',
            "def runtime_payload(inspect_payload: object)",
            "def runtime_identity(inspect_payload: object)",
            "def self_test()",
            "volatile manifest metadata changed runtime identity",
            "RootFS change did not change runtime identity",
            "Config change did not change runtime identity",
            "docker inspect must return exactly one image",
        )
        failures.extend(
            f"{path_label(image_identity, root)}: runtime identity checker must include `{token}`"
            for token in identity_required
            if token not in identity_source
        )

    container_entrypoint = root / "scripts" / "coverage" / "run-in-container.sh"
    if not container_entrypoint.exists():
        failures.append(
            f"{path_label(container_entrypoint, root)}: coverage container entrypoint is missing"
        )
    else:
        entrypoint_source = container_entrypoint.read_text(encoding="utf-8")
        entrypoint_required = (
            '"${KUC_COVERAGE_RUNTIME:-}" != "container"',
            '^runtime-v1:sha256:[0-9a-f]{64}$',
            "container coverage requires a validated runtime image identity",
        )
        failures.extend(
            f"{path_label(container_entrypoint, root)}: coverage container entrypoint must include `{token}`"
            for token in entrypoint_required
            if token not in entrypoint_source
        )
