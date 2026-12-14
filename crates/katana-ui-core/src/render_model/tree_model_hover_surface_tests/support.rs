#[path = "support/assertions.rs"]
mod assertions;
#[path = "support/fixtures.rs"]
mod fixtures;

pub(super) use assertions::HoverAssertions;
pub(super) use fixtures::HoverFixtures;
