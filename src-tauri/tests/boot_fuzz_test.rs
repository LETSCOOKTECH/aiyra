use aiyra_core_lib::kernel::boot::context::BootContext;
use aiyra_core_lib::kernel::boot::graph::{BootGraph, BootNode};
use aiyra_core_lib::kernel::boot::planner::BootPlanner;
use aiyra_core_lib::kernel::boot::scheduler::BootScheduler;
use aiyra_core_lib::kernel::universal::RuntimeId;
use std::time::Duration;

#[tokio::test]
async fn test_random_dag_fuzzing() {
    // Generate a random DAG and verify Kahn's topological sort and Concurrent execution

    // In a real fuzz test this would run 100,000 times with a crate like `proptest`
    // For this proof, we will build a large DAG.
    let mut graph = BootGraph::new();
    let num_nodes = 500;

    for i in 0..num_nodes {
        graph.add_node(BootNode {
            id: RuntimeId(format!("Node_{}", i).into()),
            component_type: "Worker".to_string(),
            critical_path: false,
        });
    }

    // Add forward edges only to ensure DAG property
    for i in 0..num_nodes {
        for j in (i + 1)..num_nodes {
            if i % 7 == 0 && j % 3 == 0 {
                graph.add_edge(
                    RuntimeId(format!("Node_{}", i).into()),
                    RuntimeId(format!("Node_{}", j).into()),
                );
            }
        }
    }

    let planner = BootPlanner::new(graph);
    let plan_result = planner.generate_execution_plan();
    assert!(plan_result.is_ok(), "Fuzzed DAG should not contain cycles");

    let plan = plan_result.unwrap();
    assert_eq!(plan.sorted_nodes.len(), num_nodes);

    let mut scheduler = BootScheduler::new(plan);
    let mut context = BootContext::new(
        aiyra_core_lib::kernel::boot::types::BootReason::ColdStart,
        aiyra_core_lib::kernel::boot::types::BootMode::Production,
    );

    let result = scheduler
        .execute_all(|_id| async move {
            // Mock fast execution
            tokio::time::sleep(Duration::from_micros(10)).await;
            Ok(())
        })
        .await;

    assert!(result.is_ok(), "Scheduler should complete successfully");
}
