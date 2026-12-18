use hopsmith::planner::{Plan, Planner};
use bitcoin::Network;

#[test]
fn test_planner_create_plan() {
    let planner = Planner::new(Network::Regtest);
    let plan = planner.create_plan();

    // Add assertions to verify the plan's correctness
    assert_eq!(plan.inputs.len(), 1);
    assert_eq!(plan.outputs.len(), 2);
    // Add more assertions as needed
}
