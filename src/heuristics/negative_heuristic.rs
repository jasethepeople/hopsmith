use super::{Heuristic, HeuristicResult};
use bitcoin::Transaction;

pub struct NegativeHeuristic;

impl Heuristic for NegativeHeuristic {
    fn evaluate(&self, _tx: &Transaction) -> HeuristicResult {
        HeuristicResult::Negative
    }
}
