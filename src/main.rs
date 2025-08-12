use crate::flow::execution::{self, Executable};
use log::{debug, error, info};
use std::process::ExitCode;

mod flow;
mod links;
mod nodes;
mod setup;

fn main() -> ExitCode {
    run()
}

fn run() -> ExitCode {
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
    info!("Execution queue built successfully");

    let mut data_state = flow::state::DataState::new(&graph);
    info!("Data state initialized successfully");

    let mut insertions_prev = 0;
    let total_nodes = execution_queue.len();
    let must_insert_within = total_nodes * 2 + 1;
    let clean_queues_every = (total_nodes / 2) + 1;
    while execution_queue.len() > 0 {
        let node_id = match execution_queue.pop() {
            Some(id) => id,
            None => {
                info!("Execution queue is empty, exiting.");
                break;
            }
        };

        let node = graph.must_get_node(node_id);

        info!("Executing node: {}", node_id);
        match node.exec(&mut data_state) {
            Ok(true) => {
                info!(
                    "Node {} execution completed successfully, all done and removing from queue",
                    node_id
                );
            }
            Ok(false) => {
                info!(
                    "Node {} execution completed successfully, re-adding to queue",
                    node_id
                );
                execution_queue.push(node_id);
            }
            Err(e) => {
                error!("Error executing node {}: {}", node_id, e);
                return 3.into();
            }
        }

        let pop_count = execution_queue.pop_count();
        if pop_count % clean_queues_every == 0 {
            data_state.clean_queues();
        }
        if pop_count % must_insert_within == 0 {
            let insertions = data_state.insertions_count();
            if insertions - insertions_prev == 0 {
                error!("No new data inserted in {} executions, exiting. This should never happen; something is wrong with the source code. Please contact the manufacturer.", must_insert_within);
                debug!("{:?}", data_state);
                return 4.into();
            }
            insertions_prev = insertions;
        }
    }

    #[cfg(debug_assertions)] 
    {
        let non_zero_pointers = data_state.get_non_zero_pointers();
        for (port, pointer) in non_zero_pointers.iter() {
            debug!("Port {:?} has non-zero pointer: {}", port, pointer);
        }
        if non_zero_pointers.len() > 0 {
            return 5.into();
        }
    }


    return 0.into();
}
