use crate::state::{UserChain, Vote};

impl UserChain {
    pub fn cast_vote(&mut self, proposal_id: u64, choice: String) {
        self.votes.push(Vote { proposal_id, choice });
    }

    pub fn tally(&self) -> std::collections::HashMap<u64, std::collections::HashMap<String, u64>> {
        let mut results = std::collections::HashMap::new();
        for vote in &self.votes {
            let entry = results.entry(vote.proposal_id).or_insert(std::collections::HashMap::new());
            *entry.entry(vote.choice.clone()).or_insert(0) += 1;
        }
        results
    }
}
