pub mod state;
pub mod contract;

use state::UserChain;
use std::collections::HashMap;

pub struct VotingApp {
    pub chains: std::collections::HashMap<u64, UserChain>, // u64 = chain_id
}

impl VotingApp {
    pub fn new() -> Self {
        Self { chains: std::collections::HashMap::new() }
    }

    pub fn cast_vote(&mut self, chain_id: u64, proposal_id: u64, choice: String) {
        let chain = self.chains.entry(chain_id).or_insert(UserChain::new());
        chain.cast_vote(proposal_id, choice);
    }

    pub fn get_results(&self, chain_id: u64) -> Option<HashMap<u64, HashMap<String, u64>>> {
        self.chains.get(&chain_id).map(|c| c.tally())
    }
}
