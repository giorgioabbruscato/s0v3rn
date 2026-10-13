//! Sprint 1.5 integration: seal → memory store → unseal.

use sovereign_crypto::Identity;
use sovereign_storage::{IdentityKeyStore, MemoryIdentityStore};

#[test]
fn seal_persist_unseal_round_trip() {
    let store = MemoryIdentityStore::new();
    let identity = Identity::generate().expect("generate");
    let pin = "sprint1-persist-pin";
    let sealed = identity.seal_with_pin(pin).expect("seal");

    store
        .save(identity.public_id(), &sealed)
        .expect("save");
    let loaded = store.load(identity.public_id()).expect("load");
    let restored = Identity::unseal_with_pin(&loaded, pin).expect("unseal");
    assert_eq!(identity.public_id(), restored.public_id());

    store.delete(identity.public_id()).expect("delete");
    assert!(store.load(identity.public_id()).is_err());
}
