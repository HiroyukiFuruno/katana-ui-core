mod actions;
mod model;

pub use actions::{SourceAddressAction, SourceAddressEvent, SourceAddressSubmission};
pub use model::{
    SourceAddressEntry, SourceAddressPresentation, SourceAddressStrip,
    SourceAddressSubmissionPolicy,
};

#[cfg(test)]
#[path = "model_tests.rs"]
mod model_tests;
#[cfg(test)]
mod tests;
