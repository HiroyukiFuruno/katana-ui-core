use super::types::{
    NativeFrameObservations, NativeImeEvidenceArtifact, NativeImeVerificationError,
    NativeImeVerificationExpectations, RgbaCropObservation,
};

use serde::Serialize;

use sha2::{Digest, Sha256};

use std::{error::Error, fmt};

pub const SCHEMA_VERSION: &str = "kuc.native-ime-evidence.v1";

pub const EXPECTED_SCALARS: [u32; 2] = [0x2b50, 0xfe0f];

const SHA256_HEX_LEN: usize = 64;

const ALPHA_CHANNEL: usize = 3;

#[path = "verification_frame.rs"]
mod frame;

#[cfg(test)]
#[path = "verification/tests.rs"]
mod tests;

#[path = "verification/native_observations_error.rs"]
mod native_observations_error;
use native_observations_error::{contains_japanese, digest_json, is_sha256};

#[path = "verification/verify_crop.rs"]
mod verify_crop;
use verify_crop::serialization;
