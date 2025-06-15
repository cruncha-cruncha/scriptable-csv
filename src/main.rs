use crate::flow::data;

mod flow;
mod links;
mod nodes;
mod setup;

fn main() {
    let (config, graph) = match setup::parse::parse_json("./test_data.json") {
        Ok((config, graph)) => (config, graph),
        Err(e) => {
            println!("Error parsing JSON: {}", e);
            return;
        }
    };

    match setup::validate::validate(&config, &graph) {
        Ok(_) => println!("Validation successful"),
        Err(e) => {
            println!("Validation failed:");
            for error in e {
                println!("  - {}", error);
            }
            return;
        }
    }

    let execution_sequence = flow::plan::build_execution_sequence(&graph);

    println!("Execution sequence: {:?}", execution_sequence);

    let run_config = flow::waterfall::WaterfallConfig {
        dry_run: config.dry_run,
    };
    let mut data = flow::data::Data::new();

    for node_id in execution_sequence {
        let node = graph.get_node(node_id).expect("Node not found in graph");
        let result = flow::waterfall::Waterfall::exec_waterfall(node, &run_config, &data, &graph);
        println!("Errors in node {}: {:?}", node_id, result.errors);
        println!("Warnings in node {}: {:?}", node_id, result.warnings);
        if !result.errors.is_empty() || !result.warnings.is_empty() {
            println!("Node {} execution failed with errors or warnings", node_id);
            break;
        }
        println!("output: {:?}", &result.data);
        data.concat(result.data);
    }

    test_lua();
}

fn test_lua() {
    let mut builder = flow::builder::FunctionBuilder::new(&vec!["t"]);
    builder
        .add_code(r#"return t["a"] + t["b"]"#)
        .expect("Failed to add code");

    let lua_table = builder.create_table();
    lua_table
        .set("a", 1)
        .expect("Failed to set Lua table value");
    lua_table
        .set("b", 2)
        .expect("Failed to set Lua table value");

    let result: i32 = builder.call(lua_table).expect("Failed to call function");
    println!("Result of Lua function: {}", result);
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
