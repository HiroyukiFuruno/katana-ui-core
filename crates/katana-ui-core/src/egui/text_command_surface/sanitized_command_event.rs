use super::sanitized_command_projection::{
    CommandCapability, SanitizedCommandCapabilityRejection, SanitizedCommandDropdownItem,
    SanitizedCommandItem, SanitizedCommandProjection,
};

use crate::molecule::command_chrome::{CommandChromeToolbarEvent, FloatingCommandToolbarEvent};

use sha2::{Digest, Sha256};

const COMMAND_TARGET_SIGNATURE_BYTES: usize = 32;

pub(super) struct SanitizedCommandActivationTransport {
    target: SanitizedCommandRoutedTarget,
    revision: u64,
    correlation: String,
}

struct SanitizedCommandRoutedTarget {
    signature: [u8; COMMAND_TARGET_SIGNATURE_BYTES],
    capability: Option<CommandCapability>,
}

fn target_id<T>(namespace: &str, target: &T) -> String
where
    T: TargetFingerprint,
{
    format!("{namespace}-{}", target.target_fingerprint())
}

trait TargetFingerprint {
    fn target_fingerprint(&self) -> String;
}

impl TargetFingerprint for SanitizedCommandItem {
    fn target_fingerprint(&self) -> String {
        self.target().stable_fingerprint()
    }
}

impl TargetFingerprint for SanitizedCommandDropdownItem {
    fn target_fingerprint(&self) -> String {
        self.target().stable_fingerprint()
    }
}

fn event_correlation(root_identity_fingerprint: &str, revision: u64) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"kuc.sanitized-command-correlation/v1");
    hasher.update(root_identity_fingerprint.as_bytes());
    hasher.update(revision.to_le_bytes());
    hex::encode(hasher.finalize())
}

#[cfg(test)]
#[path = "sanitized_command_event_tests.rs"]
mod tests;

#[path = "sanitized_command_event/route_activation_command.rs"]
mod route_activation_command;
pub(super) use route_activation_command::route_command_events;
