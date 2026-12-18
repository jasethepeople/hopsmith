use std::collections::HashMap;

use algorithms::adversary_simulator::simulate_adversary;
use algorithms::LinkageReport;

#[test]
fn test_simulate_adversary() {
    let psbt = "heuristic_1 some_transaction_data";
    let graph_context = HashMap::new();

    let report = simulate_adversary(psbt, &graph_context);

    assert_eq!(report.heuristic_hits.len(), 1);
    assert!(report.heuristic_hits.contains_key("heuristic_1"));
    assert_eq!(report.linkage_score, 10);
    assert_eq!(report.cluster_delta, 2);
    assert!(report.explanation.contains("linkage score of 10"));
    assert!(report.explanation.contains("low risk"));
    assert!(report.explanation.contains("expect approximately 2 new UTXOs"));
}

#[test]
fn test_simulate_adversary_no_hits() {
    let psbt = "some_transaction_data";
    let graph_context = HashMap::new();

    let report = simulate_adversary(psbt, &graph_context);

    assert_eq!(report.heuristic_hits.len(), 0);
    assert_eq!(report.linkage_score, 0);
    assert_eq!(report.cluster_delta, 0);
    assert!(report.explanation.contains("linkage score of 0"));
    assert!(report.explanation.contains("low risk"));
    assert!(report.explanation.contains("expect approximately 0 new UTXOs"));
}
