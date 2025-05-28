mod setup;
mod nodes;
// mod operators;

use std::{fs::File, io::BufReader};

use setup::validate::validate;
use serde_json::Value;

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
}

fn read_json(filepath: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let f = File::open(filepath)?;
    let br = BufReader::new(f);
    let v: Value = serde_json::from_reader(br)?;
    Ok(v)
}

// for single-thread execution:
// 1. give all data link starts a unique id (control links should all be known)
// 2. create KNOWN_DATA; a list of data that is known, each corresponding to a data link start
// 3. find all nodes with no data inputs / nodes with all KNOWN_DATA incoming links, form list TO_PROCESS
// 4. take top node N from TO_PROCESS, or exit if none
// 5. if not all needed incoming data is known, discard N, go to step 3
// 6. process N, adding to KNOWN_DATA as needed
// 6. find all immediate downstream nodes, then order them by the number of incoming data links
// 7. append this list to the end of TO_PROCESS
// 8. go to step 4

// need to know: what nodes to run in what order
// for each node: what input files to use, and what output file names
// node links are: an id, port_num, and port_type. call a function with the link id to get the actual file
// combine input file and input folder nodes. Take in all csv files in folder if folder node, let the user sort that out

// how to handle csv headers that are missing? Just try our best?
// configure row append nodes rejection behaviour on mismatched csv headers?
// global strict / relaxed mode for header matching?
// YES! three levels of error handling: ignore, warn, fail

// how is the column reorder node going to work, even in strict mode?
// NO! simply define your expected output column order, unknown columns get stuck on the end

// get rid of chart output nodes, use excel if you want to do that
// that way everything can handle multi_shot? No! control nodes cannot
// actually, get rid of selector control nodes, they suck. That means the terminus port is gone too
// SO: everything can handle multi_shot data
// when embedding a flow into another flow, figure out if the output is multi_shot how? collapse the flow to just input, output, and row append nodes, and see what happens?
// rust cannot handle embedded flows, so just ignore them for now
// when you export a flow, it will bring all embedded flows up to the surface for you

fn build_execution_plan() {

}

// need a tricky internal representation of the csv, which can do column and row operations (and can be rotated??) - lol nope
// most nodes are called with a function (f, r) => { ... }, where 'r' is the row and 'f' lets you access controls (literals and functions, through f("literal_name") or f("func_name", arg1, arg2))
// some nodes are called with a function (f, r1, r2) => { ... }, where 'r1' and 'r2' are rows, and 'f' lets you access controls (literals and functions)
// function controls must define arguments that they can be passed from the enclosing code.
// So if I have a function doSomething with params (x,y); it's called like f("doSomething", arg1, arg2), and actually executed like doSomething(f, arg1, arg2) so it has access to any functions coming into the original node.
// - The doSomething get's access to it's own f argument, so 'f' is an illegal param name
