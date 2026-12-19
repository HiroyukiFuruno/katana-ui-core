import unittest
from .commit_msg_allows_workspace_self_dependency_version_change_without_evidence import (
    CommitMsgAllowsWorkspaceSelfDependencyVersionChangeWithoutEvidenceMethods,
)
from .existing_repository_hook_runs_before_dispatcher_policy import (
    ExistingRepositoryHookRunsBeforeDispatcherPolicyMethods,
)
from .pre_push_accepts_head_source_only_for_current_branch_and_head_sha import (
    PrePushAcceptsHeadSourceOnlyForCurrentBranchAndHeadShaMethods,
)
from .pre_push_rejects_dependency_update_without_evidence import (
    PrePushRejectsDependencyUpdateWithoutEvidenceMethods,
)
from .readme_only_normal_branch_uses_actual_documentation_hooks import (
    ReadmeOnlyNormalBranchUsesActualDocumentationHooksMethods,
)


class KucHookPolicyTest(
    ReadmeOnlyNormalBranchUsesActualDocumentationHooksMethods,
    PrePushAcceptsHeadSourceOnlyForCurrentBranchAndHeadShaMethods,
    ExistingRepositoryHookRunsBeforeDispatcherPolicyMethods,
    CommitMsgAllowsWorkspaceSelfDependencyVersionChangeWithoutEvidenceMethods,
    PrePushRejectsDependencyUpdateWithoutEvidenceMethods,
    unittest.TestCase,
):
    pass
