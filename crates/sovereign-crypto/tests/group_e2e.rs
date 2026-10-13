//! Sprint 5 Task 5.7: group chat end-to-end.

use sovereign_crypto::{Group, Identity};

#[test]
fn five_members_hundred_messages_add_remove() {
    let creator = Identity::generate().unwrap();
    let mut members = Vec::new();
    for i in 0..4 {
        members.push(format!("member-{i}"));
    }
    let mut g = Group::create(&creator, &members).unwrap();
    assert_eq!(g.member_count(), 5);
    let creator_id = creator.public_id().to_string();

    for i in 0..100u32 {
        let m = g.seal_message(format!("g-{i}").as_bytes()).unwrap();
        for mem in std::iter::once(creator_id.as_str()).chain(members.iter().map(|s| s.as_str())) {
            if g.contains(mem) {
                assert_eq!(g.open_message(mem, &m).unwrap(), format!("g-{i}").as_bytes());
            }
        }
    }

    g.add_member("late".into()).unwrap();
    let after_add = g.seal_message(b"hi-late").unwrap();
    assert_eq!(g.open_message("late", &after_add).unwrap(), b"hi-late");

    g.remove_member("member-0").unwrap();
    let after_rm = g.seal_message(b"secret").unwrap();
    assert!(g.open_message("member-0", &after_rm).is_err());
    assert_eq!(g.open_message(&creator_id, &after_rm).unwrap(), b"secret");
}
