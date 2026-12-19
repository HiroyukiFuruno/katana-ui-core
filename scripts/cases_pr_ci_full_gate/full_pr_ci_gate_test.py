from __future__ import annotations
import unittest
from .normal_pr_and_release_coverage_paths_remain_formal import (
    NormalPrAndReleaseCoveragePathsRemainFormalMethods,
)
from .release_documents_use_verified_just_entrypoints import ReleaseDocumentsUseVerifiedJustEntrypointsMethods


class FullPrCiGateTest(
    ReleaseDocumentsUseVerifiedJustEntrypointsMethods,
    NormalPrAndReleaseCoveragePathsRemainFormalMethods,
    unittest.TestCase,
):
    pass
