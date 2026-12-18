use super::{Heuristic, HeuristicResult};
use bitcoin::Transaction;

pub struct AdversarialHeuristic;

impl Heuristic for AdversarialHeuristic {
    fn evaluate(&self, _tx: &Transaction) -> HeuristicResult {
        HeuristicResult::Adversarial
    }
}
