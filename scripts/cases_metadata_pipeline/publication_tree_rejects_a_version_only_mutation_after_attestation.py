from __future__ import annotations
from .context import MODULE


class PublicationTreeRejectsAVersionOnlyMutationAfterAttestationMethods:
    def test_publication_tree_rejects_a_version_only_mutation_after_attestation(self) -> None:
        self.write_tree("0.7.2")
        head = self.commit("attested metadata patch")
        self.write_tree("0.7.3")
        merge = self.commit("publication version mutation")
        with self.assertRaises(ValueError):
            MODULE.require_publication_tree(self.repo, head, merge)
