use serde::Serialize;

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

#[derive(Debug, Clone, Serialize)]
pub struct ValidationErr {
    pub message: String,
    pub location: ValidationErrLocation,
}

#[derive(Debug, Clone, Serialize)]
pub enum ValidationErrLocation {
    Port {
        node_id: u32,
        port_num: u32,
    },
    Node {
        node_id: u32,
    },
    Link {
        start: ValidationErrLinkPort,
        end: ValidationErrLinkPort,
    },
    Graph {},
}

#[derive(Debug, Clone, Serialize)]
pub struct ValidationErrLinkPort {
    pub node_id: u32,
    pub port_num: u32,
}

// this is purely static validation of the json config file
// do not validate that input files and output directories exist yet: that should happen at runtime
pub fn validate(_config: &Config, graph: &Graph) -> Result<(), Vec<ValidationErr>> {
    let mut errors: Vec<ValidationErr> = Vec::new();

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

fn no_duplicate_links(graph: &Graph) -> Result<(), Vec<ValidationErr>> {
    log::trace!("Checking for duplicate links");
    let mut errors: Vec<ValidationErr> = Vec::new();
    let mut link_set: HashSet<(u32, u32, u32, u32)> = HashSet::new();

    for link in graph.iter_links() {
        let key = (
            link.start.node_id,
            link.start.port_num,
            link.end.node_id,
            link.end.port_num,
        );

        if !link_set.insert(key) {
            errors.push(ValidationErr {
                message: format!(
                    "Duplicate link found: {}:{} -> {}:{}",
                    link.start.node_id, link.start.port_num, link.end.node_id, link.end.port_num
                ),
                location: ValidationErrLocation::Link {
                    start: ValidationErrLinkPort {
                        node_id: link.start.node_id,
                        port_num: link.end.port_num,
                    },
                    end: ValidationErrLinkPort {
                        node_id: link.end.node_id,
                        port_num: link.end.port_num,
                    },
                },
            });
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn no_loop_links(graph: &Graph) -> Result<(), Vec<ValidationErr>> {
    log::trace!("Checking for loops on individual nodes");
    let mut errors: Vec<ValidationErr> = Vec::new();

    for link in graph.iter_links() {
        if link.start.node_id == link.end.node_id {
            errors.push(ValidationErr {
                message: format!(
                    "Link cannot loop back to the same node ({}).",
                    link.start.node_id
                ),
                location: ValidationErrLocation::Link {
                    start: ValidationErrLinkPort {
                        node_id: link.start.node_id,
                        port_num: link.start.port_num,
                    },
                    end: ValidationErrLinkPort {
                        node_id: link.end.node_id,
                        port_num: link.end.port_num,
                    },
                },
            });
        }
    }

    log::debug!("Found {} errors: {:?}", errors.len(), errors);
    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

// graph must be acyclic (gimme that DAG)
fn no_cycles(graph: &Graph) -> Result<(), ValidationErr> {
    log::trace!("Checking for cycles in the graph");
    let node_ids: HashSet<u32> = graph.iter_nodes().map(|node| node.id()).collect();

    if node_ids.is_empty() {
        return Ok(());
    }

    // 'remove' all nodes that have no incoming edges (aka there is no link that ends at the node)
    let mut removed_nodes: HashSet<u32> = node_ids
        .difference(&graph.iter_links().map(|link| link.end.node_id).collect())
        .cloned()
        .collect();

    // did we find any new nodes to remove?
    let mut removed_len = removed_nodes.len();
    let mut found_nodes = removed_len > 0;

    // iteratively 'remove' nodes with no incoming edges, and ignore their links
    // aka Kahn's Algorithm for topological sorting, but we don't actually care about the sort
    while found_nodes {
        let valid_links_ends = &graph
            .iter_links()
            .filter_map(|link| {
                if removed_nodes.contains(&link.start.node_id)
                    || removed_nodes.contains(&link.end.node_id)
                {
                    None
                } else {
                    Some(link.end.node_id)
                }
            })
            .collect::<HashSet<u32>>();

        removed_nodes = node_ids.difference(valid_links_ends).cloned().collect();
        found_nodes = removed_nodes.len() > removed_len;
        removed_len = removed_nodes.len();
    }

    if removed_len < node_ids.len() {
        return Err(ValidationErr {
            message: "Graph is cyclic.".to_string(),
            location: ValidationErrLocation::Graph {},
        });
    }

    Ok(())
}

fn unique_input_function_names(graph: &Graph) -> Result<(), Vec<ValidationErr>> {
    log::trace!("Checking that all exported input function names are unique");
    let mut errors: Vec<ValidationErr> = Vec::new();
    let mut function_names: HashSet<String> = HashSet::new();

    for node in graph.iter_nodes() {
        let func_node = match node {
            Node::InputFunction(ref func_node) => func_node,
            _ => continue, // Only interested in InputFunction nodes
        };

        if func_node.data.exposed.is_empty() {
            continue;
        }

        let name = func_node.data.exposed.clone();

        if !function_names.insert(name.clone()) {
            errors.push(ValidationErr {
                message: format!(
                    "Duplicate input function name found: \"{}\". All exported function names must be unique.",
                    name,
                ),
                location: ValidationErrLocation::Node {
                    node_id: node.id()
                },
            });
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn unique_input_literal_names(graph: &Graph) -> Result<(), Vec<ValidationErr>> {
    log::trace!("Checking that all exported input literal names are unique");
    let mut errors: Vec<ValidationErr> = Vec::new();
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
            errors.push(ValidationErr {
                message: format!(
                    "Duplicate input literal name found: \"{}\". All exported input literal names must be unique.",
                    literal_node.data.name,
                ),
                location: ValidationErrLocation::Node {
                    node_id: node.id()
                },
            });
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn valid_link_start_end(graph: &Graph) -> Result<(), Vec<ValidationErr>> {
    log::trace!("Checking that all link start and end points are valid:\n- known start and end node_ids;\n- start and end ports exist on the nodes;\n- start is a spawn;\n- end is a terminus/aggregator/oneshot;\n- oneshot is not multi;\n- start port and end port have same data type\n- start port and link have same data type");
    let mut errors: Vec<ValidationErr> = Vec::new();

    for link in graph.iter_links() {
        let start_node = match graph.get_node(link.start.node_id) {
            Some(node) => node,
            None => {
                errors.push(ValidationErr {
                    message: format!("Link starts at unknown node ID: {}", link.start.node_id),
                    location: ValidationErrLocation::Link {
                        start: ValidationErrLinkPort {
                            node_id: link.start.node_id,
                            port_num: link.start.port_num,
                        },
                        end: ValidationErrLinkPort {
                            node_id: link.end.node_id,
                            port_num: link.end.port_num,
                        },
                    },
                });
                continue;
            }
        };

        let end_node = match graph.get_node(link.end.node_id) {
            Some(node) => node,
            None => {
                errors.push(ValidationErr {
                    message: format!("Link ends at unknown node ID: {}", link.end.node_id),
                    location: ValidationErrLocation::Link {
                        start: ValidationErrLinkPort {
                            node_id: link.start.node_id,
                            port_num: link.start.port_num,
                        },
                        end: ValidationErrLinkPort {
                            node_id: link.end.node_id,
                            port_num: link.end.port_num,
                        },
                    },
                });
                continue;
            }
        };

        let start_port = match start_node.get_port(&link.start) {
            Some(port) => port,
            None => {
                errors.push(ValidationErr {
                    message: format!(
                        "Link starts at a port that doesn't exist: port number {} on node id {}",
                        link.start.port_num, link.start.node_id
                    ),
                    location: ValidationErrLocation::Link {
                        start: ValidationErrLinkPort {
                            node_id: link.start.node_id,
                            port_num: link.start.port_num,
                        },
                        end: ValidationErrLinkPort {
                            node_id: link.end.node_id,
                            port_num: link.end.port_num,
                        },
                    },
                });
                continue;
            }
        };

        let end_port = match end_node.get_port(&link.end) {
            Some(port) => port,
            None => {
                errors.push(ValidationErr {
                    message: format!(
                        "Link ends at a port that doesn't exist: port number {} on node id {}",
                        link.end.port_num, link.end.node_id
                    ),
                    location: ValidationErrLocation::Link {
                        start: ValidationErrLinkPort {
                            node_id: link.start.node_id,
                            port_num: link.start.port_num,
                        },
                        end: ValidationErrLinkPort {
                            node_id: link.end.node_id,
                            port_num: link.end.port_num,
                        },
                    },
                });
                continue;
            }
        };

        if start_port.port_type != PortType::Spawn {
            errors.push(ValidationErr {
                message: format!(
                    "Link start port must be a spawn type, found {:?} instead",
                    start_port.port_type
                ),
                location: ValidationErrLocation::Link {
                    start: ValidationErrLinkPort {
                        node_id: link.start.node_id,
                        port_num: link.start.port_num,
                    },
                    end: ValidationErrLinkPort {
                        node_id: link.end.node_id,
                        port_num: link.end.port_num,
                    },
                },
            });
            continue;
        }

        if end_port.port_type != PortType::Terminus
            && end_port.port_type != PortType::OneShot
            && end_port.port_type != PortType::Aggregator
        {
            errors.push(ValidationErr {
                message: format!(
                "Link end port must be a terminus, oneshot, or aggregator type, found {:?} instead",
                end_port.port_type
            ),
                location: ValidationErrLocation::Link {
                    start: ValidationErrLinkPort {
                        node_id: link.start.node_id,
                        port_num: link.start.port_num,
                    },
                    end: ValidationErrLinkPort {
                        node_id: link.end.node_id,
                        port_num: link.end.port_num,
                    },
                },
            });
            continue;
        }

        if end_port.port_type == PortType::OneShot && link.content.multi_shot {
            errors.push(ValidationErr {
                message: format!(
                    "Link end port is oneshot but link is multi-shot (at port {} on node {})",
                    link.end.port_num, link.end.node_id
                ),
                location: ValidationErrLocation::Link {
                    start: ValidationErrLinkPort {
                        node_id: link.start.node_id,
                        port_num: link.start.port_num,
                    },
                    end: ValidationErrLinkPort {
                        node_id: link.end.node_id,
                        port_num: link.end.port_num,
                    },
                },
            });
            continue;
        }

        if start_port.data_type != end_port.data_type {
            errors.push(ValidationErr {
                message: format!(
                    "Link start and end port data types do not match: {:?} vs {:?}",
                    start_port.data_type, end_port.data_type
                ),
                location: ValidationErrLocation::Link {
                    start: ValidationErrLinkPort {
                        node_id: link.start.node_id,
                        port_num: link.start.port_num,
                    },
                    end: ValidationErrLinkPort {
                        node_id: link.end.node_id,
                        port_num: link.end.port_num,
                    },
                },
            });
            continue;
        }

        if link.content.data_type != start_port.data_type {
            errors.push(ValidationErr {
                message: format!(
                    "Link content data type does not match start port data type: {:?} vs {:?}",
                    start_port.data_type, link.content.data_type
                ),
                location: ValidationErrLocation::Link {
                    start: ValidationErrLinkPort {
                        node_id: link.start.node_id,
                        port_num: link.start.port_num,
                    },
                    end: ValidationErrLinkPort {
                        node_id: link.end.node_id,
                        port_num: link.end.port_num,
                    },
                },
            });
            continue;
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn one_link_per_terminus(graph: &Graph) -> Result<(), Vec<ValidationErr>> {
    log::trace!("Ensuring that each terminus port has at most one incoming link");
    let mut errors: Vec<ValidationErr> = Vec::new();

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
                errors.push(ValidationErr { message: format!(
                    "Multiple links connected to a terminus or oneshot port; these only support a single link.",
                ), location: ValidationErrLocation::Port{
                    node_id: node.id(),
                    port_num,
                } });
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn validate_nodes(graph: &Graph) -> Result<(), Vec<ValidationErr>> {
    log::trace!("Calling ValidateNode traits on every node");
    let mut errors: Vec<ValidationErr> = Vec::new();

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

fn single_shot_code_links(graph: &Graph) -> Result<(), Vec<ValidationErr>> {
    log::trace!("Checking that all code-content links are single-shot");
    let mut errors: Vec<ValidationErr> = Vec::new();

    for link in graph.iter_links() {
        if link.content.data_type == ContentDataType::Code && link.content.multi_shot {
            errors.push(ValidationErr {
                message: format!(
                    "Control links must be single-shot, found a multi-shot control link.",
                ),
                location: ValidationErrLocation::Link {
                    start: ValidationErrLinkPort {
                        node_id: link.start.node_id,
                        port_num: link.start.port_num,
                    },
                    end: ValidationErrLinkPort {
                        node_id: link.end.node_id,
                        port_num: link.end.port_num,
                    },
                },
            });
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

// do not validate that input files and output directories exist yet: that should happen at runtime
// this is purely static validation: do values make sense?
pub trait ValidateNode {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr>;
    fn validate_other(&self, graph: &Graph) -> Result<(), ValidationErr>;
}
