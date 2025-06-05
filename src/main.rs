mod flow;
mod nodes;
mod setup;

use std::{fs::File, io::BufReader};
use flow::context::AddContext;
use serde_json::Value;
use setup::validate::validate;

fn main() {
    // read json file
    let json_data = read_json("./test_data.json").expect("Unable to parse JSON");

    // parse json file
    let config = match setup::parse::parse_config(&json_data) {
        Ok(config) => config,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };
    let links = match setup::parse::parse_links(&json_data) {
        Ok(links) => links,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };
    let nodes = match setup::parse::parse_nodes(&json_data) {
        Ok(nodes) => nodes,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    // validate the parsed data
    match validate(&nodes, &links) {
        Ok(_) => println!("Validation successful"),
        Err(e) => {
            println!("Validation failed: {}", e);
            return;
        }
    }

    let execution_sequence = flow::plan::build_execution_sequence(&nodes, &links);

    let node_lookup: std::collections::HashMap<u32, &setup::Node::Node> = nodes
        .iter()
        .map(|node| (node.id(), node))
        .collect();

    for node_id in &execution_sequence {
        println!("Node ID: {}", node_id);

        // get upstream functions
        let upstream_functions = flow::plan::get_upstream_functions(*node_id, &links);

        // create a context builder
        let mut context_builder = flow::context::ContextBuilder::new();

        // call add_context on this node and all upstream functions
        if let Some(node) = nodes.iter().find(|n| n.id() == *node_id) {
            node.add_context(&node_lookup, &links, &mut context_builder);
        }

        for func_id in &upstream_functions {
            if let Some(node) = nodes.iter().find(|n| n.id() == *func_id) {
                node.add_context(&node_lookup, &links, &mut context_builder);
            }
        }

        // call dry_run on this node
        // TODO

        // call execute on this node
        // TODO
    }

}

fn read_json(filepath: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let f = File::open(filepath)?;
    let br = BufReader::new(f);
    let v: Value = serde_json::from_reader(br)?;
    Ok(v)
}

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