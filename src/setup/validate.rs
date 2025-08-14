use crate::{
    flow::graph::Graph,
    links::{
        link::ContentDataType,
        port::{HasPorts, PortType},
    },
    nodes::node::Node,
    setup::config::Config,
};
use std::collections::HashSet;

pub fn validate(_config: &Config, graph: &Graph) -> Result<(), Vec<String>> {
    let mut errors: Vec<String> = Vec::new();

    // each link must serve a distinct purpose
    match no_duplicate_links(graph) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // links cannot loop back to the same node
    match no_loop_links(graph) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // at most one link per terminus port (and oneshot port)
    match one_link_per_terminus(graph) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // ports exist, spawn -> oneshot/terminus/aggregator, content types match, and oneshot is not multi_shot
    match valid_link_start_end(graph) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // all code-content links must be single-shot
    match single_shot_code_links(graph) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // graph must not have any cycles
    match no_cycles(graph) {
        Ok(_) => {}
        Err(e) => {
            errors.push(e);
        }
    }

    // every input function must have a unique name (if set)
    match unique_input_function_names(graph) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // every input literal must have a unique name (if set)
    match unique_input_literal_names(graph) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // see ValidateNode trait for details
    match validate_nodes(graph) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn no_duplicate_links(graph: &Graph) -> Result<(), Vec<String>> {
    log::trace!("Checking for duplicate links");
    let mut errors: Vec<String> = Vec::new();
    let mut link_set: HashSet<(u32, u32, u32, u32)> = HashSet::new();

    for link in graph.iter_links() {
        let key = (
            link.start.node_id,
            link.start.port_num,
            link.end.node_id,
            link.end.port_num,
        );

        if !link_set.insert(key) {
            errors.push(format!(
                "Duplicate link found: {}:{} -> {}:{}",
                link.start.node_id, link.start.port_num, link.end.node_id, link.end.port_num
            ));
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn no_loop_links(graph: &Graph) -> Result<(), Vec<String>> {
    log::trace!("Checking for loops on individual nodes");
    let mut errors: Vec<String> = Vec::new();

    for link in graph.iter_links() {
        if link.start.node_id == link.end.node_id {
            errors.push(format!(
                "Link cannot loop back to the same node: {} -> {}",
                link.start.node_id, link.end.node_id
            ));
        }
    }

    log::debug!("Found {} errors: {:?}", errors.len(), errors);
    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn no_cycles(graph: &Graph) -> Result<(), String> {
    log::trace!("Checking for cycles in the graph");
    let node_ids: HashSet<u32> = graph.iter_nodes().map(|node| node.id()).collect();

    if node_ids.is_empty() {
        return Ok(());
    }

    let start_nodes: Vec<u32> = node_ids
        .difference(&graph.iter_links().map(|link| link.end.node_id).collect())
        .cloned()
        .collect();

    if start_nodes.is_empty() {
        return Err("No start nodes found, graph may be cyclic".to_string());
    }

    for start_node in start_nodes {
        let mut investigating = vec![start_node];
        let mut visited = std::collections::HashSet::new();
        while investigating.len() > 0 {
            let node_id = investigating.pop().unwrap();
            if visited.contains(&node_id) {
                return Err(format!(
                    "Cycle detected in the graph at node ID: {}",
                    node_id
                ));
            }
            visited.insert(node_id);
            for link in graph.iter_links() {
                if link.start.node_id == node_id {
                    investigating.push(link.end.node_id);
                }
            }
        }
    }

    Ok(())
}

fn unique_input_function_names(graph: &Graph) -> Result<(), Vec<String>> {
    log::trace!("Checking that all exported input function names are unique");
    let mut errors: Vec<String> = Vec::new();
    let mut function_names: HashSet<String> = HashSet::new();

    for node in graph.iter_nodes() {
        let func_node = match node {
            Node::InputFunction(ref func_node) => func_node,
            _ => continue, // Only interested in InputFunction nodes
        };

        if func_node.data.exposed.is_none() {
            continue;
        }

        let name = func_node
            .data
            .exposed
            .as_ref()
            .map_or(String::new(), |exposed| exposed.clone());

        if !function_names.insert(name.clone()) {
            errors.push(format!(
                "Duplicate input function name found: {}, at node id {}",
                name,
                node.id()
            ));
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn unique_input_literal_names(graph: &Graph) -> Result<(), Vec<String>> {
    log::trace!("Checking that all exported input literal names are unique");
    let mut errors: Vec<String> = Vec::new();
    let mut literal_names: HashSet<String> = HashSet::new();

    for node in graph.iter_nodes() {
        let literal_node = match node {
            Node::InputLiteral(ref literal_node) => literal_node,
            _ => continue, // Only interested in InputLiteral nodes
        };

        if !literal_node.data.exposed {
            continue;
        }

        if !literal_names.insert(literal_node.data.name.clone()) {
            errors.push(format!(
                "Duplicate input literal name found: {}, at node id {}",
                literal_node.data.name,
                node.id()
            ));
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn valid_link_start_end(graph: &Graph) -> Result<(), Vec<String>> {
    log::trace!("Checking that all link start and end points are valid:\n- known start and end node_ids;\n- start and end ports exist on the nodes;\n- start is a spawn;\n- end is a terminus/aggregator/oneshot;\n- oneshot is not multi;\n- start port and end port have same data type\n- start port and link have same data type");
    let mut errors: Vec<String> = Vec::new();

    for link in graph.iter_links() {
        let start_node = match graph.get_node(link.start.node_id) {
            Some(node) => node,
            None => {
                errors.push(format!(
                    "Link starts at unknown node ID: {}",
                    link.start.node_id
                ));
                continue;
            }
        };

        let end_node = match graph.get_node(link.end.node_id) {
            Some(node) => node,
            None => {
                errors.push(format!(
                    "Link ends at unknown node ID: {}",
                    link.end.node_id
                ));
                continue;
            }
        };

        let start_port = match start_node.get_port(&link.start) {
            Some(port) => port,
            None => {
                errors.push(format!(
                    "Start port not found for link: {}:{}",
                    link.start.node_id, link.start.port_num
                ));
                continue;
            }
        };

        let end_port = match end_node.get_port(&link.end) {
            Some(port) => port,
            None => {
                errors.push(format!(
                    "End port not found for link: {}:{}",
                    link.end.node_id, link.end.port_num
                ));
                continue;
            }
        };

        if start_port.port_type != PortType::Spawn {
            errors.push(format!(
                "Link start port must be a spawn type, found: {:?}, at {}:{}",
                start_port.port_type, link.start.node_id, link.start.port_num
            ));
            continue;
        }

        if end_port.port_type != PortType::Terminus
            && end_port.port_type != PortType::OneShot
            && end_port.port_type != PortType::Aggregator
        {
            errors.push(format!(
                "Link end port must be a terminus, oneshot, or aggregator type, found: {:?}, at {}:{}",
                end_port.port_type, link.end.node_id, link.end.port_num
            ));
            continue;
        }

        if end_port.port_type == PortType::OneShot && link.content.multi_shot {
            errors.push(format!(
                "Link end port is oneshot but link is multi-shot: {}:{} -> {}:{}",
                link.start.node_id, link.start.port_num, link.end.node_id, link.end.port_num
            ));
            continue;
        }

        if start_port.data_type != end_port.data_type {
            errors.push(format!(
                "Link data types do not match: {}:{} ({:?}), {}:{} ({:?})",
                link.start.node_id,
                link.start.port_num,
                start_port.data_type,
                link.end.node_id,
                link.end.port_num,
                end_port.data_type
            ));
            continue;
        }

        if link.content.data_type != start_port.data_type {
            errors.push(format!(
                "Link content data type does not match start port data type: {:?} ({}:{}), content: {:?}",
                start_port.data_type,
                link.start.node_id,
                link.start.port_num,
                link.content.data_type
            ));
            continue;
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn one_link_per_terminus(graph: &Graph) -> Result<(), Vec<String>> {
    log::trace!("Ensuring that each terminus port has at most one incoming link");
    let mut errors: Vec<String> = Vec::new();

    for node in graph.iter_nodes() {
        let terminus_ports: Vec<u32> = graph
            .links_by_node(node.id())
            .iter()
            .filter_map(|link| {
                let description = match node.get_port(&link.end) {
                    Some(port) => port,
                    None => return None, // must be an outgoing link, skip it
                };

                match description.port_type {
                    PortType::Terminus | PortType::OneShot => Some(link.end.port_num),
                    _ => None,
                }
            })
            .collect();

        let mut seen_ports = HashSet::new();
        for port_num in terminus_ports {
            if !seen_ports.insert(port_num) {
                errors.push(format!(
                    "Duplicate link found for terminus or oneshot port {}:{}",
                    node.id(),
                    port_num
                ));
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn validate_nodes(graph: &Graph) -> Result<(), Vec<String>> {
    log::trace!("Calling ValidateNode traits on every node");
    let mut errors: Vec<String> = Vec::new();

    for node in graph.iter_nodes() {
        match node.validate_link_logic(graph) {
            Ok(_) => {}
            Err(e) => {
                errors.push(e);
            }
        }

        match node.validate_other(graph) {
            Ok(_) => {}
            Err(e) => {
                errors.push(e);
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn single_shot_code_links(graph: &Graph) -> Result<(), Vec<String>> {
    log::trace!("Checking that all code-content links are single-shot");
    let mut errors: Vec<String> = Vec::new();

    for link in graph.iter_links() {
        if link.content.data_type == ContentDataType::Code && link.content.multi_shot {
            errors.push(format!(
                "Control links must be single-shot, found multi-shot at {}:{}",
                link.start.node_id, link.start.port_num
            ));
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

pub trait ValidateNode {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String>;
    fn validate_other(&self, graph: &Graph) -> Result<(), String>;
}
