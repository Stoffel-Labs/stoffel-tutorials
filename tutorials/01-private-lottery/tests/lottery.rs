use private_lottery_tutorial::{normal, private};

#[test]
fn trusted_server_sees_entries() {
    let entries = [
        normal::Entry {
            participant: "alice",
            ticket: 101,
        },
        normal::Entry {
            participant: "bob",
            ticket: 202,
        },
    ];
    assert_eq!(
        normal::server_visible_facts(&entries),
        vec!["alice:101", "bob:202"]
    );
}

#[test]
fn private_lottery_reveals_only_winner() {
    let participants = ["alice", "bob", "cara"];
    let output = private::authorized_output(&participants, &[7, 11, 6]).unwrap();
    // The host model sees only the final authorization shape: the participant
    // associated with the winning private ticket. It does not expose every
    // private ticket as an application output.
    assert_eq!(output.winner, "cara");
}
