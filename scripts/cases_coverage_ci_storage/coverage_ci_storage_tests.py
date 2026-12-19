from __future__ import annotations
import unittest
from .direct_cleanup_acquires_guard_on_fixture import DirectCleanupAcquiresGuardOnFixtureMethods
from .failure_artifact_keeps_coverage_reports_and_storage_state import (
    FailureArtifactKeepsCoverageReportsAndStorageStateMethods,
)
from .full_gate_admission_binds_scoped_checkout_to_pr_head import (
    FullGateAdmissionBindsScopedCheckoutToPrHeadMethods,
)
from .github_hosted_cleanup_removes_only_fixture_target import (
    GithubHostedCleanupRemovesOnlyFixtureTargetMethods,
)
from .report_failure_keeps_exit_status_and_metadata import ReportFailureKeepsExitStatusAndMetadataMethods
from .run_container_preserves_volume_on_interruption_and_missing_evidence import (
    RunContainerPreservesVolumeOnInterruptionAndMissingEvidenceMethods,
)
from .runner_storage_reclamation_only_prunes_regenerable_caches import (
    RunnerStorageReclamationOnlyPrunesRegenerableCachesMethods,
)
from .shared_registry_and_unknown_dynamic_target_are_not_auto_removed import (
    SharedRegistryAndUnknownDynamicTargetAreNotAutoRemovedMethods,
)


class CoverageCiStorageTests(
    RunnerStorageReclamationOnlyPrunesRegenerableCachesMethods,
    FullGateAdmissionBindsScopedCheckoutToPrHeadMethods,
    GithubHostedCleanupRemovesOnlyFixtureTargetMethods,
    DirectCleanupAcquiresGuardOnFixtureMethods,
    FailureArtifactKeepsCoverageReportsAndStorageStateMethods,
    SharedRegistryAndUnknownDynamicTargetAreNotAutoRemovedMethods,
    RunContainerPreservesVolumeOnInterruptionAndMissingEvidenceMethods,
    ReportFailureKeepsExitStatusAndMetadataMethods,
    unittest.TestCase,
):
    pass
