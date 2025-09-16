use crate::flow::execution::{self, Executable};
use clap::Parser;
use std::process::ExitCode;

mod flow;
mod links;
mod nodes;
mod setup;

#[derive(clap::Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    file: Option<String>,
}

fn main() -> ExitCode {
    run()
}

fn run() -> ExitCode {
    env_logger::init();
    log::info!("Starting Small Data Flow");

    let args = Args::parse();
    let file_path = args.file.unwrap_or_else(|| "./csv-spec.json".to_string());

    let (config, graph) = match setup::parse::parse_json(&file_path) {
        Ok((config, graph)) => (config, graph),
        Err(e) => {
            log::error!("Error parsing JSON: {}", e);
            return 1.into();
        }
    };
    log::info!("JSON csv spec parsed successfully");

    match setup::validate::validate(&config, &graph) {
        Err(e) => {
            log::error!("Validation failed:");
            for error in e {
                log::error!("  - {}", error.message);
            }
            return 2.into();
        }
        _ => {}
    }
    log::info!("JSON csv spec validated successfully");

    let mut execution_queue = execution::ExecutionQueue::build(&graph);
    log::info!(
        "Execution queue built successfully, with {} nodes",
        execution_queue.len()
    );

    let mut data_state = flow::state::DataState::new(&file_path, &graph);
    log::info!("Data state initialized successfully");

    let mut insertions_prev = 0;
    let total_nodes = execution_queue.len();
    let must_insert_within = total_nodes * 2 + 1;
    let clean_queues_every = (total_nodes / 2) + 1;
    while execution_queue.len() > 0 {
        let node_id = match execution_queue.pop() {
            Some(id) => id,
            None => {
                log::debug!("Execution queue is empty, exiting.");
                break;
            }
        };

        let node = graph.must_get_node(node_id);

        match node.exec(&mut data_state) {
            Ok(true) => {
                log::debug!(
                    "node {} completed successfully, all done and removing from queue",
                    node_id
                );
            }
            Ok(false) => {
                log::debug!(
                    "node {} completed successfully, re-adding to queue",
                    node_id
                );
                execution_queue.push(node_id);
            }
            Err(e) => {
                log::error!("Error executing node {}: {}", node_id, e);
                return 3.into();
            }
        }

        let pop_count = execution_queue.pop_count();
        if pop_count % clean_queues_every == 0 {
            data_state.clean(&execution_queue.active_nodes());
        }
        if pop_count % must_insert_within == 0 {
            let insertions = data_state.insertions_count();
            if insertions - insertions_prev == 0 {
                log::error!("No new data inserted in {} executions, exiting. This should never happen; something is wrong with the source code. Please contact the manufacturer.", must_insert_within);
                // this output is ugly, but can be formatted with a bad JS formatter (like https://beautifier.io/)
                log::debug!("{:?}", data_state);
                return 4.into();
            }
            insertions_prev = insertions;
        }
    }

    #[cfg(debug_assertions)]
    data_state.clean(&execution_queue.active_nodes());

    log::info!("All done");

    return 0.into();
}

pub fn quick_validate(
    config: setup::config::Config,
    nodes: nodes::utils::Nodes,
    links: links::utils::Links,
) -> Vec<setup::validate::ValidationErr> {
    let graph = flow::graph::Graph::new(nodes, links);

    match setup::validate::validate(&config, &graph) {
        Ok(_) => {
            return vec![];
        }
        Err(errors) => {
            return errors;
        }
    }
}


