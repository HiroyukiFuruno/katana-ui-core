native_coverage_runtime_id() {
  {
    printf '%s\n' native-linux
    uname -a
    sha256sum "$(command -v Xvfb)"
    if [[ -f /etc/os-release ]]; then
      sha256sum /etc/os-release
    fi
    ldd --version 2>&1 | sed -n '1p'
  } | sha256sum | awk '{ print $1 }'
}

case "${coverage_runtime:-}" in
  container)
    if [[ ! "${coverage_image_id}" =~ ^runtime-v1:sha256:[0-9a-f]{64}$ ]]; then
      echo "container coverage requires a validated runtime image identity" >&2
      exit 1
    fi
    ;;
  native)
    if [[ -n "${coverage_image_id}" ]]; then
      echo "native coverage does not accept KUC_COVERAGE_IMAGE_ID" >&2
      exit 1
    fi
    coverage_image_id="native-linux:$(native_coverage_runtime_id)"
    ;;
  *)
    echo "KUC_COVERAGE_RUNTIME must be native or container" >&2
    exit 1
    ;;
esac

coverage_production_digest() {
  find \
    crates/katana-ui-core/src \
    crates/katana-ui-core-storybook/src \
    examples/kuc-consumer-app/src \
    -type f \
    -name '*.rs' \
    ! -name 'tests.rs' \
    ! -name '*_tests.rs' \
    ! -path '*/tests/*' \
    ! -path '*_tests/*' \
    -print0 \
    | sort -z \
    | xargs -0 -r sha256sum \
    | sha256sum \
    | awk '{ print $1 }'
}

coverage_profile_signature() {
  {
    printf '%s\n' \
      'version=3' \
      'scope=full-workspace' \
      'packages=katana-ui-core,katana-ui-core-storybook,kuc-consumer-app' \
      'targets=all' \
      'features=all' \
      'profile-test-opt-level=0'
    printf 'runtime-image-id=%s\n' "${coverage_image_id}"
    printf 'production-digest=%s\n' "$(coverage_production_digest)"
    sha256sum \
      Cargo.toml \
      Cargo.lock \
      Justfile \
      scripts/run-strict-coverage.sh \
      scripts/coverage/target.sh \
      scripts/coverage/profile.sh \
      scripts/coverage/report.sh \
      scripts/coverage/execution.sh \
      scripts/test_coverage_xvfb.py \
      scripts/assert-strict-coverage-json.py \
      scripts/assert-strict-coverage-lcov.py \
      scripts/strict_coverage_lcov_support/*.py \
      scripts/coverage/run_test_binaries_support/*.py \
      scripts/coverage/run-test-binaries.py \
      scripts/coverage/image-runtime-id.py \
      scripts/coverage/run-container.sh \
      scripts/coverage/run-in-container.sh \
      scripts/coverage/registry-rustc.sh \
      scripts/coverage/with-dependency-cache.sh \
      scripts/coverage/Dockerfile \
      crates/katana-ui-core/Cargo.toml \
      crates/katana-ui-core-storybook/Cargo.toml \
      examples/kuc-consumer-app/Cargo.toml
    while IFS= read -r -d '' optional_input; do
      sha256sum "${optional_input}"
    done < <(
      {
        if [[ -d .cargo ]]; then
          find .cargo -maxdepth 1 -type f \( -name config -o -name config.toml \) -print0
        fi
        find . -maxdepth 1 -type f \
          \( -name rust-toolchain -o -name rust-toolchain.toml \) -print0
      } | sort -z
    )
    rustc -vV
    run_cargo llvm-cov --version
  } | sha256sum | awk '{ print $1 }'
}
