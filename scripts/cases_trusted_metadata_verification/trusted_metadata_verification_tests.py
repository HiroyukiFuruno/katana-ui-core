from __future__ import annotations
import unittest
from .publication_binds_the_base_owned_run_and_pr_artifact_independently import (
    PublicationBindsTheBaseOwnedRunAndPrArtifactIndependentlyMethods,
)
from .set_up import SetUpMethods


class TrustedMetadataVerificationTests(
    SetUpMethods,
    PublicationBindsTheBaseOwnedRunAndPrArtifactIndependentlyMethods,
    unittest.TestCase,
):
    pass
