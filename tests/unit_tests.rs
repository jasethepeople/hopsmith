use hopsmith::heuristics::{Heuristic, HeuristicResult};
use bitcoin::Transaction;

fn empty_tx() -> Transaction {
    // bitcoin 0.32 removed empty_tx(); this is the same empty
    // transaction the tests always used (the heuristics under test ignore
    // the transaction's contents).
    Transaction {
        version: bitcoin::transaction::Version(2),
        lock_time: bitcoin::absolute::LockTime::ZERO,
        input: vec![],
        output: vec![],
    }
}

struct PositiveHeuristic;

impl Heuristic for PositiveHeuristic {
    fn evaluate(&self, _tx: &Transaction) -> HeuristicResult {
        HeuristicResult::Positive
    }
}

struct NegativeHeuristic;

impl Heuristic for NegativeHeuristic {
    fn evaluate(&self, _tx: &Transaction) -> HeuristicResult {
        HeuristicResult::Negative
    }
}

struct AdversarialHeuristic;

impl Heuristic for AdversarialHeuristic {
    fn evaluate(&self, _tx: &Transaction) -> HeuristicResult {
        HeuristicResult::Adversarial
    }
}

#[test]
fn test_positive_heuristic() {
    let tx = empty_tx();
    let heuristic = PositiveHeuristic;
    assert_eq!(heuristic.evaluate(&tx), HeuristicResult::Positive);
}

#[test]
fn test_negative_heuristic() {
    let tx = empty_tx();
    let heuristic = NegativeHeuristic;
    assert_eq!(heuristic.evaluate(&tx), HeuristicResult::Negative);
}

#[test]
fn test_adversarial_heuristic() {
    let tx = empty_tx();
    let heuristic = AdversarialHeuristic;
    assert_eq!(heuristic.evaluate(&tx), HeuristicResult::Adversarial);
}
