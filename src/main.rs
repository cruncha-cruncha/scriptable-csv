use crate::flow::execution::{self, Executable};
use log::{error, info};
use std::process::ExitCode;

mod flow;
mod links;
mod nodes;
mod setup;

fn main() -> ExitCode {
    env_logger::init();
    info!("Starting Small Data Flow");

    let (config, graph) = match setup::parse::parse_json("./csv-spec.json") {
        Ok((config, graph)) => (config, graph),
        Err(e) => {
            error!("Error parsing JSON: {}", e);
            return 1.into();
        }
    };
    info!("JSON csv spec parsed successfully");

    match setup::validate::validate(&config, &graph) {
        Err(e) => {
            error!("Validation failed:");
            for error in e {
                error!("  - {}", error);
            }
            return 2.into();
        }
        _ => {}
    }
    info!("JSON csv spec validated successfully");

    let mut execution_queue = execution::ExecutionQueue::build(&graph);
    let total_nodes = execution_queue.len();
    info!("Execution queue built successfully");

    let mut data_state = flow::state::DataState::new(&graph);
    info!("Data state initialized successfully");

    let mut iter_count = 0;
    while execution_queue.len() > 0 && iter_count < 100 {
        iter_count += 1;

        let node_id = match execution_queue.pop() {
            Some(id) => id,
            None => {
                info!("Execution queue is empty, exiting.");
                break;
            }
        };

        let node = match graph.get_node(node_id) {
            Some(n) => n,
            None => {
                panic!("Node not found in graph: {}", node_id);
            }
        };

        info!("Executing node: {}", node_id);
        match node.exec(&mut data_state) {
            Ok(true) => {
                info!(
                    "Node {} execution completed successfully, all done and removing from queue",
                    node_id
                );
            }
            Ok(false) => {
                info!("Node {} execution completed successfully, re-adding to queue", node_id);
                execution_queue.push(node_id);
            }
            Err(e) => {
                error!("Error executing node {}: {}", node_id, e);
                return 3.into();
            }
        }

        if iter_count % total_nodes == 0 {
            data_state.clean_queues();
        }
    }

    // TODO: remove this later, and put in better safety checks
    if iter_count >= 100 {
        error!("Execution queue processing exceeded safety limit, exiting.");
        return 4.into();
    }

    return 0.into();
}
