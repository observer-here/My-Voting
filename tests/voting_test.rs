use crate::state::UserChain;

#[test]
fn test_cast_vote_and_tally() {
    let mut chain = UserChain::new();
    chain.cast_vote(1, "Option A".to_string());
    chain.cast_vote(1, "Option B".to_string());
    chain.cast_vote(1, "Option A".to_string());

    let results = chain.tally();
    assert_eq!(results[&1]["Option A"], 2);
    assert_eq!(results[&1]["Option B"], 1);
}
