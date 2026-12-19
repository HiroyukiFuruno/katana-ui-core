from __future__ import annotations
import unittest
from .set_up import SetUpMethods
from .verify_rejects_recorded_tree_that_is_not_the_tested_sha_tree import (
    VerifyRejectsRecordedTreeThatIsNotTheTestedShaTreeMethods,
)


class NativeCandidateArtifactTests(
    SetUpMethods,
    VerifyRejectsRecordedTreeThatIsNotTheTestedShaTreeMethods,
    unittest.TestCase,
):
    pass
