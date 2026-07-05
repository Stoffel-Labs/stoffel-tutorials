use private_matchmaking_tutorial::{normal, private};

#[test]
fn rankings_are_derived_from_feature_vectors() {
    let daters = normal::sample_daters();
    let (_proposers, _receivers, proposer_rankings, receiver_rankings) =
        normal::rankings_from_features(&daters);

    // Alice and Bob both prefer outdoors, so they rank outdoors receivers first
    // in public receiver-list order. River prefers books and ranks Devon first.
    assert_eq!(proposer_rankings["alice"], vec!["casey", "emery", "devon"]);
    assert_eq!(proposer_rankings["bob"], vec!["casey", "emery", "devon"]);
    assert_eq!(proposer_rankings["river"], vec!["devon", "casey", "emery"]);

    // Casey prefers books, so Casey ranks Bob first. Devon prefers outdoors,
    // so Devon ranks Alice first by public proposer-list tie-break.
    assert_eq!(receiver_rankings["casey"], vec!["bob", "alice", "river"]);
    assert_eq!(receiver_rankings["devon"], vec!["alice", "river", "bob"]);
    assert_eq!(receiver_rankings["emery"], vec!["alice", "river", "bob"]);
}

#[test]
fn feature_based_gale_shapley_matching() {
    let daters = normal::sample_daters();
    let matches = normal::gale_shapley_from_daters(&daters);
    assert_eq!(matches["bob"], "casey");
    assert_eq!(matches["alice"], "emery");
    assert_eq!(matches["river"], "devon");
}

#[test]
fn normal_platform_sees_full_feature_and_preference_vectors() {
    let daters = normal::sample_daters();
    let visible = normal::platform_visible_daters(&daters);
    let alice = visible.iter().find(|dater| dater.name == "alice").unwrap();
    assert_eq!(alice.feature_one_hot, [1, 0]);
    assert_eq!(alice.preference_one_hot, [1, 0]);
}

#[test]
fn authorized_per_user_output_does_not_include_feature_vectors() {
    let daters = normal::sample_daters();
    let matches = private::compute_authorized_matches_from_daters(&daters);
    assert_eq!(
        private::output_for_user("alice", &matches),
        private::UserOutput {
            matched_with: Some("emery")
        }
    );
}
