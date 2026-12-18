use super::{Heuristic, HeuristicResult};
use bitcoin::Transaction;

pub struct PositiveHeuristic;

impl Heuristic for PositiveHeuristic {
    fn evaluate(&self, _tx: &Transaction) -> HeuristicResult {
        HeuristicResult::Positive
    }
}
