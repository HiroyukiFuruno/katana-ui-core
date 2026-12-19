from __future__ import annotations
import unittest
from .auto_parent_search_prefilters_product_history_before_semantic_digest import (
    AutoParentSearchPrefiltersProductHistoryBeforeSemanticDigestMethods,
)
from .duplicate_parent_proofs_fail_closed import DuplicateParentProofsFailClosedMethods
from .publication_tree_rejects_a_version_only_mutation_after_attestation import (
    PublicationTreeRejectsAVersionOnlyMutationAfterAttestationMethods,
)
from .set_up import SetUpMethods


class MetadataPipelineTests(
    SetUpMethods,
    DuplicateParentProofsFailClosedMethods,
    AutoParentSearchPrefiltersProductHistoryBeforeSemanticDigestMethods,
    PublicationTreeRejectsAVersionOnlyMutationAfterAttestationMethods,
    unittest.TestCase,
):
    pass
