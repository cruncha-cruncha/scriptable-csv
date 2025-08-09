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

// fn test_lua() {
//     let mut builder = flow::scripting::ScriptBuilder::new(&vec!["t"]);
//     builder
//         .add_code(r#"return t["a"] + t["b"]"#);

//     let lua_table = builder.create_table();
//     lua_table
//         .set("a", 1)
//         .expect("Failed to set Lua table value");
//     lua_table
//         .set("b", 2)
//         .expect("Failed to set Lua table value");

//     let result: i32 = builder.call(lua_table).expect("Failed to call function");
//     println!("Result of Lua function: {}", result);
// }

// need to know: what nodes to run in what order
// for each node: what input files to use, and what output file names
// node links are: an id, port_num, and port_type. call a function with the link id to get the actual file
// combine input file and input folder nodes. Take in all csv files in folder if folder node, let the user sort that out

// how to handle csv headers that are missing? Just try our best?
// configure row append nodes rejection behaviour on mismatched csv headers?
// global strict / relaxed mode for header matching?
// YES! three levels of error handling: ignore, warn, fail

// when embedding a flow into another flow, figure out if the output is multi_shot how? collapse the flow to just input, output, and row append nodes, and see what happens?
// rust cannot handle embedded flows, so just ignore them for now
// when you export a flow, it will bring all embedded flows up to the surface for you

// need a tricky internal representation of the csv, which can do column re-order operations easily

// "dry run" mode, which just validates csv headers and all js?

// control_spawn - accepts any number of control_aggregator connections (only control nodes)
// control_aggregator - accepts any number of control_spawn connections (most nodes, except control nodes)
// data_spawn - accepts any number of data_terminus and/or data_aggregator connections (most nodes)
// data_terminus - accepts exactly zero or one data_spawn connections (most nodes, except input nodes and row aggregator)
// data_aggregator - accepts any number of data_spawn (only row aggregator nodes)

// input nodes turn into data_terminus targets
// output nodes turn into data_spawn targets, only if their data_spawns are unconnected
//   all output nodes should have data_spawn targets

// https://en.wikipedia.org/wiki/Topological_sorting
