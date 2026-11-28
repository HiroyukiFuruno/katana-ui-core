use super::super::super::{ConsumerArtifactPlanError, format_artifact_error};

struct ArtifactOnlyFormat<'a>(&'a ConsumerArtifactPlanError);

impl std::fmt::Display for ArtifactOnlyFormat<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        format_artifact_error(self.0, formatter)
    }
}

#[test]
#[should_panic(expected = "core errors are formatted before artifact errors")]
fn artifact_formatter_rejects_a_core_error_sent_to_the_wrong_dispatcher() {
    let _ = format!(
        "{}",
        ArtifactOnlyFormat(&ConsumerArtifactPlanError::EmptyPlan)
    );
}
