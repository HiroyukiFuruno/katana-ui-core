use super::support::{map_root_error, next_issued_plan_identity};
use super::{
    ConsumerArtifactPlanError, ConsumerArtifactPlanV1, ConsumerArtifactPlanV2,
    ConsumerArtifactStageBinding, GenericEffectClass, GenericInteractionClass,
    IssuedConsumerArtifactPlan, MULTI_STAGE_SCHEMA_VERSION, SCHEMA_VERSION,
};
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRootFactory, KucUnicodeColorGlyphEvidenceOptions,
};
use std::collections::{BTreeMap, BTreeSet};

/// KUC issuer for opaque consumer artifact plans.
#[derive(Debug, Clone)]
pub struct ConsumerArtifactPlanIssuer {
    pub(super) unicode_evidence_options: KucUnicodeColorGlyphEvidenceOptions,
}

impl ConsumerArtifactPlanIssuer {
    #[must_use]
    pub fn new() -> Self {
        Self::with_unicode_evidence_options(
            super::unicode_evidence::artifact_unicode_evidence_options(),
        )
    }

    /// Supplies a release-verified color-emoji pin for artifact Unicode evidence.
    #[must_use]
    pub fn with_unicode_evidence_options(
        unicode_evidence_options: KucUnicodeColorGlyphEvidenceOptions,
    ) -> Self {
        Self {
            unicode_evidence_options,
        }
    }
}

impl Default for ConsumerArtifactPlanIssuer {
    fn default() -> Self {
        Self::new()
    }
}

impl ConsumerArtifactPlanIssuer {
    pub fn issue(
        &self,
        plan: ConsumerArtifactPlanV1,
    ) -> Result<IssuedConsumerArtifactPlan, ConsumerArtifactPlanError> {
        if plan.schema_version != SCHEMA_VERSION {
            return Err(ConsumerArtifactPlanError::UnsupportedSchemaVersion(
                plan.schema_version,
            ));
        }
        self.issue_bindings(plan.initial_revision, plan.bindings, true)
    }

    /// Issues a generic variable-length plan while keeping v1 sequence semantics unchanged.
    pub fn issue_v2(
        &self,
        plan: ConsumerArtifactPlanV2,
    ) -> Result<IssuedConsumerArtifactPlan, ConsumerArtifactPlanError> {
        if plan.schema_version != MULTI_STAGE_SCHEMA_VERSION {
            return Err(ConsumerArtifactPlanError::UnsupportedSchemaVersion(
                plan.schema_version,
            ));
        }
        self.issue_bindings(plan.initial_revision, plan.bindings, false)
    }

    fn issue_bindings(
        &self,
        initial_revision: u64,
        mut bindings: Vec<ConsumerArtifactStageBinding>,
        requires_full_editor_sequence: bool,
    ) -> Result<IssuedConsumerArtifactPlan, ConsumerArtifactPlanError> {
        self.validate_bindings(&bindings)?;
        self.validate_sequence(&bindings, requires_full_editor_sequence)?;
        self.validate_revisions(&bindings, initial_revision)?;
        let root = self.retain_root(&mut bindings)?;
        Ok(IssuedConsumerArtifactPlan {
            root,
            bindings,
            unicode_evidence_options: self.unicode_evidence_options.clone(),
            next_stage: 0,
            prepared_stage: None,
            failed_stage: None,
            root_revision: initial_revision,
            receipt_root_identity_fingerprint: None,
            issuance_nonce: next_issued_plan_identity(),
            issued_receipts: BTreeMap::new(),
        })
    }

    fn validate_bindings(
        &self,
        bindings: &[ConsumerArtifactStageBinding],
    ) -> Result<(), ConsumerArtifactPlanError> {
        if bindings.is_empty() {
            return Err(ConsumerArtifactPlanError::EmptyPlan);
        }
        let mut leaves = BTreeSet::new();
        for binding in bindings {
            if binding.effect != GenericEffectClass::NoHostEffect {
                return Err(ConsumerArtifactPlanError::UnsupportedEffectClass(
                    binding.effect,
                ));
            }
            if !leaves.insert(binding.leaf.clone()) {
                return Err(ConsumerArtifactPlanError::DuplicateLeaf(
                    binding.leaf.0.clone(),
                ));
            }
            if binding.search_navigation_key.is_some()
                && binding.interaction != GenericInteractionClass::Search
            {
                return Err(ConsumerArtifactPlanError::SearchNavigationRequiresSearchStage);
            }
            if (binding.interaction == GenericInteractionClass::Clipboard)
                != binding.clipboard_operation.is_some()
            {
                return Err(ConsumerArtifactPlanError::UnsupportedClipboardBinding);
            }
        }
        Ok(())
    }

    fn validate_sequence(
        &self,
        bindings: &[ConsumerArtifactStageBinding],
        requires_full_editor_sequence: bool,
    ) -> Result<(), ConsumerArtifactPlanError> {
        let matches_full_sequence = bindings.len()
            == GenericInteractionClass::FULL_EDITOR_SEQUENCE.len()
            && bindings
                .iter()
                .zip(GenericInteractionClass::FULL_EDITOR_SEQUENCE)
                .all(|(binding, expected)| binding.interaction == expected);
        if requires_full_editor_sequence && !matches_full_sequence {
            return Err(ConsumerArtifactPlanError::IncompleteStageSequence);
        }
        Ok(())
    }

    fn validate_revisions(
        &self,
        bindings: &[ConsumerArtifactStageBinding],
        initial_revision: u64,
    ) -> Result<(), ConsumerArtifactPlanError> {
        for (index, binding) in bindings.iter().enumerate() {
            let expected = initial_revision
                .checked_add(index as u64)
                .ok_or(ConsumerArtifactPlanError::RevisionOverflow)?;
            let actual = binding
                .token()
                .ok_or(ConsumerArtifactPlanError::StageAlreadyConsumed(index))?
                .revision();
            if actual != expected {
                return Err(ConsumerArtifactPlanError::StaleRevision {
                    stage: index,
                    expected,
                    actual,
                });
            }
        }
        Ok(())
    }

    fn retain_root(
        &self,
        bindings: &mut [ConsumerArtifactStageBinding],
    ) -> Result<super::EguiTextCommandSurfaceHostRoot, ConsumerArtifactPlanError> {
        let factory = EguiTextCommandSurfaceRootFactory::new();
        let first_token = bindings[0]
            .token()
            .ok_or(ConsumerArtifactPlanError::StageAlreadyConsumed(0))?;
        for (index, binding) in bindings.iter().enumerate().skip(1) {
            let token = binding
                .token()
                .ok_or(ConsumerArtifactPlanError::StageAlreadyConsumed(index))?;
            if !factory
                .has_same_root_identity(first_token, token)
                .map_err(map_root_error)?
            {
                return Err(ConsumerArtifactPlanError::TokenRootMismatch);
            }
        }
        if let Some(lease) = bindings[0].take_root_lease() {
            factory.retain_with_lease(lease)
        } else {
            let token = bindings[0]
                .take_token()
                .ok_or(ConsumerArtifactPlanError::StageAlreadyConsumed(0))?;
            factory.retain(token)
        }
        .map_err(map_root_error)
    }
}
