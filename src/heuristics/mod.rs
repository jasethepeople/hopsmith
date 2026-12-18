pub mod positive_heuristic;
pub mod negative_heuristic;
pub mod adversarial_heuristic;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeuristicResult {
    Positive,
    Negative,
    Adversarial,
}

pub trait Heuristic {
    fn evaluate(&self, tx: &bitcoin::Transaction) -> HeuristicResult;
}
