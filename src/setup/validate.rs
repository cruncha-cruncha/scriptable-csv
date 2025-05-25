// for every node: node.id() is unique
// for every folder input node: node.multi_file is true
// for every other input node: node.multi_file is false
// for every link: start.node_id and end.node_id exist
// for every link: start.node_id != end.node_id
// verify that no cycles exist (??)
// for every folder input node: verify downstream multi_file booleans are correct (??)
// for every node: outgoing links are valid (start.port_name + start.port_type, start.port_type + end.port_type + content.multi_file)
// for every node: incoming links are valid (end.port_name + end.port_type, end.port_type + start.port_type + content.multi_file)

// control_spawn - accepts any number of control_aggregator connections (only control nodes)
// control_aggregator - accepts any number of control_spawn connections (most nodes, except control nodes)
// data_spawn - accepts any number of data_terminus and/or data_aggregator connections (most nodes)
// data_terminus - accepts exactly zero or one data_spawn connections (most nodes, except input nodes and row aggregator)
// data_aggregator - accepts any number of data_spawn (only row aggregator nodes)

// input nodes turn into data_terminus targets
// output nodes turn into data_spawn targets, only if their data_spawns are unconnected
//   all output nodes should have data_spawn targets

// output chart nodes and all control nodes of the 'select' genus have a data_terminus, but it cannot be multi_file

// https://en.wikipedia.org/wiki/Topological_sorting

use std::collections::HashMap;

use super::{
    Link::{ContentDataType, Link, PartialLink, PortType},
    Node::Node,
};

pub fn validate(nodes: &[Node], links: &[Link]) -> Result<(), String> {
    // every node must have a unique id
    if !unique_node_ids(nodes) {
        return Err("Duplicate node IDs found".to_string());
    }

    // the start and end nodes of each link must exist
    if !link_nodes_exist(nodes, links) {
        return Err("Link nodes do not exist".to_string());
    }

    // graph must not have any cycles
    if !no_cycles(nodes, links) {
        return Err("Cycles found in the graph".to_string());
    }

    // terminus nodes can only have one link
    if !one_link_per_terminus(links) {
        return Err("Multiple links to the same terminus".to_string());
    }

    // call valid_ports() for every link
    for link in links {
        if !link.validate_no_loop() {
            return Err("Invalid link ports".to_string());
        }
        if !link.validate_direction() {
            return Err("Invalid link start/end".to_string());
        }
    }

    // for every node: get partial links, call valid_links()
    for node in nodes {
        let partial_links: Vec<PartialLink> = links
            .iter()
            .filter(|link| link.start.node_id == node.id() || link.end.node_id == node.id())
            .map(|link| link.to_partial(node.id()).unwrap())
            .collect();

        if !node.validate_ports(&partial_links) {
            return Err("Invalid ports".to_string());
        }

        if !node.validate_multi_shot(&partial_links) {
            return Err("Invalid multi-shot".to_string());
        }

        // if !node.validate_data() {
        //     return Err("Invalid data".to_string());
        // }
    }

    Ok(())
}

fn unique_node_ids(nodes: &[Node]) -> bool {
    let mut ids = std::collections::HashSet::new();
    for node in nodes {
        if !ids.insert(node.id()) {
            return false;
        }
    }
    true
}

fn link_nodes_exist(nodes: &[Node], links: &[Link]) -> bool {
    let node_ids: std::collections::HashSet<u32> = nodes.iter().map(|node| node.id()).collect();
    for link in links {
        if !node_ids.contains(&link.start.node_id) || !node_ids.contains(&link.end.node_id) {
            return false;
        }
    }
    true
}

fn no_cycles(nodes: &[Node], links: &[Link]) -> bool {
    let node_ids: std::collections::HashSet<u32> = nodes.iter().map(|node| node.id()).collect();
    let start_nodes: Vec<u32> = node_ids
        .difference(&links.iter().map(|link| link.end.node_id).collect())
        .cloned()
        .collect();

    if start_nodes.is_empty() {
        return false;
    }

    for start_node in start_nodes {
        let mut investigating = vec![start_node];
        let mut visited = std::collections::HashSet::new();
        while investigating.len() > 0 {
            let node_id = investigating.pop().unwrap();
            if visited.contains(&node_id) {
                return false;
            }
            visited.insert(node_id);
            for link in links {
                if link.start.node_id == node_id && !visited.contains(&link.end.node_id) {
                    investigating.push(link.end.node_id);
                }
            }
        }
    }

    return true;
}

fn one_link_per_terminus(links: &[Link]) -> bool {
    let mut terminus_counts: HashMap<(ContentDataType, &str), u32> = HashMap::new();
    for link in links {
        if link.end.port_type != PortType::Terminus {
            continue;
        }
        let key = (link.content.data_type, link.end.port_num.as_str());
        terminus_counts
            .entry(key)
            .and_modify(|v| *v += 1)
            .or_insert(0);
    }
    for (_, count) in terminus_counts.iter() {
        if *count > 1 {
            return false;
        }
    }
    true
}

pub trait ValidateLink {
    fn validate_no_loop(&self) -> bool;
    fn validate_direction(&self) -> bool;
}
pub trait ValidateNode {
    fn validate_ports(&self, links: &[PartialLink]) -> bool;
    fn validate_multi_shot(&self, links: &[PartialLink]) -> bool;
    fn validate_data(&self) -> bool;
}
