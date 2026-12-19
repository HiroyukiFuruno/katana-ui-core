use super::super::super::support::{
    json_bytes, preflight_output, sha256, validate_decoded_png, write_manifest,
    write_manifest_with_forced_serialization_failure, write_manifest_with_forced_write_failure,
};

use super::super::super::*;

use super::super::temp_dir;

struct FailingJsonSerialization;

impl serde::Serialize for FailingJsonSerialization {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        Err(<S::Error as serde::ser::Error>::custom(
            "intentional serialization failure",
        ))
    }
}

#[test]
fn json_bytes_maps_serialization_failure_to_a_typed_artifact_error() {
    assert!(matches!(
        json_bytes(&FailingJsonSerialization),
        Err(ConsumerArtifactPlanError::Artifact(message))
            if message == "intentional serialization failure"
    ));
}

#[test]
fn receipt_rejects_cross_binding_and_reuse() {
    let leaf = ConsumerArtifactLeafId::new("leaf-a").expect("leaf");
    let receipt = ConsumerArtifactForwardingReceipt {
        leaf: leaf.clone(),
        stage_id: "consumer-stage-0000".to_owned(),
        root_revision: 77,
        root_identity_fingerprint: sha256(b"root-a"),
        consumed: false,
        fingerprint: sha256(b"fingerprint"),
    };
    assert_eq!(
        receipt.consume_once(
            &sha256(b"root-a"),
            &ConsumerArtifactLeafId::new("leaf-b").expect("leaf"),
            "consumer-stage-0000",
            77,
        ),
        Err(ConsumerArtifactPlanError::ReceiptCrossBind)
    );
    let accepted_receipt = ConsumerArtifactForwardingReceipt {
        leaf: ConsumerArtifactLeafId::new("leaf-a").expect("leaf"),
        stage_id: "consumer-stage-0000".to_owned(),
        root_revision: 77,
        root_identity_fingerprint: sha256(b"root-a"),
        consumed: false,
        fingerprint: sha256(b"accepted-fingerprint"),
    };
    assert_eq!(
        accepted_receipt.consume_once(
            &sha256(b"root-a"),
            &ConsumerArtifactLeafId::new("leaf-a").expect("leaf"),
            "consumer-stage-0000",
            77,
        ),
        Ok(())
    );
    let reused_receipt = ConsumerArtifactForwardingReceipt {
        leaf: ConsumerArtifactLeafId::new("leaf-a").expect("leaf"),
        stage_id: "consumer-stage-0000".to_owned(),
        root_revision: 77,
        root_identity_fingerprint: sha256(b"root-a"),
        consumed: true,
        fingerprint: sha256(b"consumed-fingerprint"),
    };
    assert_eq!(
        reused_receipt.consume_once(
            &sha256(b"root-a"),
            &ConsumerArtifactLeafId::new("leaf-a").expect("leaf"),
            "consumer-stage-0000",
            77,
        ),
        Err(ConsumerArtifactPlanError::ReceiptReuse)
    );
}

#[path = "manifest/support_validates_artifacts_receipts.rs"]
mod support_validates_artifacts_receipts;
