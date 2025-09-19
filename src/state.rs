#[derive(Clone, Debug)]
pub struct Vote {
    pub proposal_id: u64,
    pub choice: String,
}

#[derive(Debug)]
pub struct UserChain {
    pub votes: Vec<Vote>,
}

impl UserChain {
    pub fn new() -> Self {
        Self { votes: vec![] }
    }
}
