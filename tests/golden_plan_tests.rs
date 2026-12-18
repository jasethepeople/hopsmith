use hopsmith::planner::{Plan, Planner};
use bitcoin::Network;
use std::fs::File;
use std::io::{self, Read};

#[test]
fn test_golden_plan() {
    let planner = Planner::new(Network::Regtest);
    let plan = planner.create_plan();

    let mut file = File::open("tests/golden_plan.bin").expect("Failed to open golden plan file");
    let mut contents = Vec::new();
    file.read_to_end(&mut contents).expect("Failed to read golden plan file");

    assert_eq!(bincode::serialize(&plan).unwrap(), contents);
}
