//! Sprint 1.5 performance: key generation budget (<2s).

use sovereign_crypto::Identity;
use std::time::{Duration, Instant};

#[test]
fn identity_generate_under_two_seconds() {
    let start = Instant::now();
    let identity = Identity::generate().expect("generate");
    let elapsed = start.elapsed();
    assert!(
        identity.public_id().starts_with("Sov_"),
        "sanity: public id prefix"
    );
    assert!(
        elapsed < Duration::from_secs(2),
        "Identity::generate took {elapsed:?}, budget is 2s"
    );
}
