use std::collections::HashMap;

pub mod adversary_simulator;

pub struct LinkageReport {
    pub heuristic_hits: HashMap<String, String>,
    pub linkage_score: u8,
    pub cluster_delta: usize,
    pub explanation: String,
}

impl LinkageReport {
    pub fn new() -> Self {
        LinkageReport {
            heuristic_hits: HashMap::new(),
            linkage_score: 0,
            cluster_delta: 0,
            explanation: String::new(),
        }
    }
}
