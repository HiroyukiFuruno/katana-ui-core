use super::{digest_json, serialization};
use serde::{Serialize, Serializer};

struct SerializationFailure;

impl Serialize for SerializationFailure {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Err(serde::ser::Error::custom(
            "intentional serialization failure",
        ))
    }
}

#[test]
fn serialization_failures_are_preserved_as_verification_errors() {
    let error = digest_json(&SerializationFailure).expect_err("fixture must fail");
    let verification_error = serialization(error);
    assert!(matches!(
        verification_error,
        super::NativeImeVerificationError::Serialization(message)
            if message.contains("intentional serialization failure")
    ));
}
