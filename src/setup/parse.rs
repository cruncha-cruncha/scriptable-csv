use crate::{
    flow::graph::Graph,
    links::utils::LinksBuilder,
    nodes::utils::NodesBuilder,
    setup::config::{self, Config},
};
use std::{fs::File, io::BufReader};

pub fn parse_json(path: &str) -> Result<(Config, Graph), String> {
    let json_data = read_json(path).map_err(|e| format!("Unable to parse JSON: {}", e))?;

    let config =
        config::from_values(&json_data).map_err(|e| format!("Error parsing config: {}", e))?;

    let nodes = NodesBuilder::new()
        .from_values(&json_data)
        .map_err(|e| format!("Error parsing nodes: {}", e))?;

    let links = LinksBuilder::new()
        .from_values(&json_data)
        .map_err(|e| format!("Error parsing links: {}", e))?;

    let graph = Graph::new(nodes, links);
    Ok((config, graph))
}

fn read_json(filepath: &str) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let f = File::open(filepath)?;
    let br = BufReader::new(f);
    let v: serde_json::Value = serde_json::from_reader(br)?;
    Ok(v)
}
