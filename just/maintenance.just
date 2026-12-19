# 同じ静的検査を重ねず、一つの依存グラフで局所証跡を生成する。
local-verification-pipeline: egui-adapter-contract native-ime-contract kuc-guardrails overlay-lifecycle-lint menu-button-contract

# 実終了結果から証跡を作り、sourceに結び付けて保存する。
release-local-verification:
    {{PROXY}}python3 scripts/release/verification_state.py produce

# workflowだけの変更は同等証跡と設定検査を再確認する。
release-refresh-verification:
    {{PROXY}}python3 scripts/release/verification_state.py refresh

# PRを変更せず、不足している工程条件を調べる。
release-state pr:
    {{PROXY}}python3 scripts/release/verification_state.py inspect --repository {{quote(RELEASE_REPO)}} --pr-number {{quote(pr)}}

# Sweep old build artifacts locally (older than 7 days)
sweep:
    @{{CARGO_GUARD}} clean -- {{CARGO_TOOL}} sweep --time 7

# Remove build artifacts
clean:
    {{CARGO_GUARD}} clean -- {{CARGO_TOOL}} clean

# Update dependency crates to latest compatible versions
update-safe:
    {{RTK_CMD}}cargo update

# Upgrade all dependency requirements, then update Cargo.lock
update:
    {{RTK_CMD}}cargo upgrade -i
    {{RTK_CMD}}cargo update

# Verify VERSION follows the published release line
release-target-check:
    bash scripts/release/verify-version.sh "{{VERSION}}"
    GH_TOKEN="${GH_TOKEN:-$(gh auth token 2>/dev/null || true)}" python3 scripts/release/verify-release-target.py --target-version "{{VERSION}}" --repo "{{RELEASE_REPO}}"

# Show recent Release workflow runs
release-status:
    gh run list --repo {{RELEASE_REPO}} --workflow Release --limit 5

# Show only KUC coverage cache volumes, including stopped-container references.
coverage-volume-preview:
    python3 scripts/coverage/volumes.py preview

# Refuse cleanup while a guarded Cargo/coverage run is active.
coverage-volume-clean:
    {{CARGO_GUARD}} clean -- python3 scripts/coverage/volumes.py remove-unused

# Real Docker regression with uniquely named disposable volumes.
coverage-volume-test:
    {{CARGO_GUARD}} run -- python3 scripts/coverage/test_volumes_docker.py
