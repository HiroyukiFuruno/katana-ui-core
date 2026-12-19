from __future__ import annotations
import unittest
from .agents_rule_change_runs_documentation_check_without_product_pipeline import (
    AgentsRuleChangeRunsDocumentationCheckWithoutProductPipelineMethods,
)
from .product_change_then_full_proof_allows_workflow_only_refresh import (
    ProductChangeThenFullProofAllowsWorkflowOnlyRefreshMethods,
)


class ReceiptRefreshSubprocessTests(
    ProductChangeThenFullProofAllowsWorkflowOnlyRefreshMethods,
    AgentsRuleChangeRunsDocumentationCheckWithoutProductPipelineMethods,
    unittest.TestCase,
):
    pass
