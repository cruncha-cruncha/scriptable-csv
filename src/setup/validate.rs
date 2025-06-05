use std::collections::{HashMap, HashSet};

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

    // each link must serve a distinct purpose
    if !no_duplicate_links(links) {
        return Err("Duplicate links found".to_string());
    }

    // graph must not have any cycles
    if !no_cycles(nodes, links) {
        return Err("Cycles found in the graph".to_string());
    }

    // terminus nodes can only have one link
    if !one_link_per_terminus(links) {
        return Err("Multiple links to the same terminus".to_string());
    }

    // every input function must have a unique name
    if !unique_input_function_names(nodes) {
        return Err("Duplicate input function names found".to_string());
    }

    for link in links {
        // start != end
        if !link.validate_no_loop() {
            return Err("Invalid link ports".to_string());
        }
        // start -> end makes sense
        if !link.validate_direction() {
            return Err("Invalid link start/end".to_string());
        }
    }

    for node in nodes {
        let partial_links: Vec<PartialLink> = links
            .iter()
            .filter(|link| link.start.node_id == node.id() || link.end.node_id == node.id())
            .map(|link| link.to_partial(node.id()).unwrap())
            .collect();

        // link ports exist on this node
        if !node.validate_ports(&partial_links) {
            return Err("Invalid ports".to_string());
        }

        // multi-shot logic makes sense
        if !node.validate_multi_shot(&partial_links) {
            return Err("Invalid multi-shot".to_string());
        }

        // data is valid (at least in isolation)
        if !node.validate_data() {
            return Err("Invalid data".to_string());
        }

        // js is valid (at least in isolation)
        if !node.validate_js() {
            return Err("Invalid JS".to_string());
        }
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

fn no_duplicate_links(links: &[Link]) -> bool {
    let mut seen: HashSet<(u32, u32, ContentDataType, &str, &str, PortType, PortType)> =
        HashSet::new();
    for link in links {
        let key = (
            link.start.node_id,
            link.end.node_id,
            link.content.data_type,
            link.start.port_num.as_str(),
            link.end.port_num.as_str(),
            link.start.port_type,
            link.end.port_type,
        );
        if !seen.insert(key) {
            return false; // Duplicate found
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
                if link.start.node_id == node_id {
                    investigating.push(link.end.node_id);
                }
            }
        }
    }

    return true;
}

fn one_link_per_terminus(links: &[Link]) -> bool {
    let mut terminus_counts: HashMap<(ContentDataType, u32, &str), u32> = HashMap::new();
    for link in links {
        if link.end.port_type != PortType::Terminus {
            continue;
        }
        let key = (
            link.content.data_type,
            link.end.node_id,
            link.end.port_num.as_str(),
        );
        terminus_counts
            .entry(key)
            .and_modify(|v| *v += 1)
            .or_insert(1);
    }
    for (_, count) in terminus_counts.iter() {
        if *count > 1 {
            return false;
        }
    }
    true
}

fn unique_input_function_names(nodes: &[Node]) -> bool {
    let mut names: HashSet<&str> = HashSet::new();
    for node in nodes {
        if let crate::setup::Node::NodeData::InputFunction(input_function) = &node.data {
            if !names.insert(input_function.name.as_str()) {
                return false;
            }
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
    fn validate_js(&self) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_node_ids() {
        let mut test_nodes = vec![
            Node {
                info: crate::setup::Node::NodeInfo {
                    id: 1,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::NodeData::ColumnNumber(
                    crate::nodes::ColumnNumber::ColumnNumber {},
                ),
            },
            Node {
                info: crate::setup::Node::NodeInfo {
                    id: 1,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::NodeData::ColumnNumber(
                    crate::nodes::ColumnNumber::ColumnNumber {},
                ),
            },
        ];
        assert_eq!(unique_node_ids(&test_nodes), false);
        test_nodes[1].info.id = 2;
        assert_eq!(unique_node_ids(&test_nodes), true);
    }

    #[test]
    fn unknown_link_nodes() {
        let test_nodes = vec![Node {
            info: crate::setup::Node::NodeInfo {
                id: 1,
                genus: crate::setup::Node::NodeGenus::ColumnNumber,
                x: 0,
                y: 0,
            },
            data: crate::setup::Node::NodeData::ColumnNumber(
                crate::nodes::ColumnNumber::ColumnNumber {},
            ),
        }];

        let mut test_links = vec![Link {
            content: crate::setup::Link::LinkContent {
                multi_shot: false,
                data_type: ContentDataType::Data,
            },
            start: crate::setup::Link::LinkPort {
                node_id: 1,
                port_type: PortType::Spawn,
                port_num: String::from("0"),
            },
            end: crate::setup::Link::LinkPort {
                node_id: 2,
                port_type: PortType::Terminus,
                port_num: String::from("0"),
            },
        }];

        assert_eq!(link_nodes_exist(&test_nodes, &test_links), false);
        test_links[0].end.node_id = 1;
        assert_eq!(link_nodes_exist(&test_nodes, &test_links), true);
    }

    #[test]
    fn unique_links() {
        let mut test_links = vec![
            Link {
                content: crate::setup::Link::LinkContent {
                    multi_shot: false,
                    data_type: ContentDataType::Data,
                },
                start: crate::setup::Link::LinkPort {
                    node_id: 1,
                    port_type: PortType::Spawn,
                    port_num: String::from("0"),
                },
                end: crate::setup::Link::LinkPort {
                    node_id: 2,
                    port_type: PortType::Terminus,
                    port_num: String::from("0"),
                },
            },
            Link {
                content: crate::setup::Link::LinkContent {
                    multi_shot: false,
                    data_type: ContentDataType::Data,
                },
                start: crate::setup::Link::LinkPort {
                    node_id: 1,
                    port_type: PortType::Spawn,
                    port_num: String::from("0"),
                },
                end: crate::setup::Link::LinkPort {
                    node_id: 2,
                    port_type: PortType::Terminus,
                    port_num: String::from("0"),
                },
            },
        ];
        assert_eq!(no_duplicate_links(&test_links), false);
        test_links[1].end.port_num = String::from("1");
        assert_eq!(no_duplicate_links(&test_links), true);
    }

    #[test]
    fn cycles() {
        let test_nodes = vec![
            Node {
                info: crate::setup::Node::NodeInfo {
                    id: 1,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::NodeData::ColumnNumber(
                    crate::nodes::ColumnNumber::ColumnNumber {},
                ),
            },
            Node {
                info: crate::setup::Node::NodeInfo {
                    id: 2,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::NodeData::ColumnNumber(
                    crate::nodes::ColumnNumber::ColumnNumber {},
                ),
            },
            Node {
                info: crate::setup::Node::NodeInfo {
                    id: 3,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::NodeData::ColumnNumber(
                    crate::nodes::ColumnNumber::ColumnNumber {},
                ),
            },
        ];

        let mut test_links = vec![
            Link {
                content: crate::setup::Link::LinkContent {
                    multi_shot: false,
                    data_type: ContentDataType::Data,
                },
                start: crate::setup::Link::LinkPort {
                    node_id: 1,
                    port_type: PortType::Spawn,
                    port_num: String::from("0"),
                },
                end: crate::setup::Link::LinkPort {
                    node_id: 2,
                    port_type: PortType::Terminus,
                    port_num: String::from("0"),
                },
            },
            Link {
                content: crate::setup::Link::LinkContent {
                    multi_shot: false,
                    data_type: ContentDataType::Data,
                },
                start: crate::setup::Link::LinkPort {
                    node_id: 2,
                    port_type: PortType::Spawn,
                    port_num: String::from("0"),
                },
                end: crate::setup::Link::LinkPort {
                    node_id: 3,
                    port_type: PortType::Terminus,
                    port_num: String::from("0"),
                },
            },
            Link {
                content: crate::setup::Link::LinkContent {
                    multi_shot: false,
                    data_type: ContentDataType::Data,
                },
                start: crate::setup::Link::LinkPort {
                    node_id: 3,
                    port_type: PortType::Spawn,
                    port_num: String::from("0"),
                },
                end: crate::setup::Link::LinkPort {
                    node_id: 2,
                    port_type: PortType::Terminus,
                    port_num: String::from("0"),
                },
            },
        ];

        assert_eq!(no_cycles(&test_nodes, &test_links), false);
        test_links[0].end.node_id = 1;
        assert_eq!(no_cycles(&test_nodes, &test_links), false);
        test_links.remove(2);
        assert_eq!(no_cycles(&test_nodes, &test_links), true);
    }

    #[test]
    fn multi_link_per_terminus() {
        let mut test_links = vec![
            Link {
                content: crate::setup::Link::LinkContent {
                    multi_shot: false,
                    data_type: ContentDataType::Data,
                },
                start: crate::setup::Link::LinkPort {
                    node_id: 1,
                    port_type: PortType::Spawn,
                    port_num: String::from("0"),
                },
                end: crate::setup::Link::LinkPort {
                    node_id: 2,
                    port_type: PortType::Terminus,
                    port_num: String::from("0"),
                },
            },
            Link {
                content: crate::setup::Link::LinkContent {
                    multi_shot: false,
                    data_type: ContentDataType::Data,
                },
                start: crate::setup::Link::LinkPort {
                    node_id: 3,
                    port_type: PortType::Spawn,
                    port_num: String::from("0"),
                },
                end: crate::setup::Link::LinkPort {
                    node_id: 2,
                    port_type: PortType::Terminus,
                    port_num: String::from("0"),
                },
            },
        ];
        assert_eq!(one_link_per_terminus(&test_links), false);
        let prev_port_num = test_links[1].end.port_num.clone();
        test_links[1].end.port_num = String::from("1");
        assert_eq!(one_link_per_terminus(&test_links), true);
        test_links[1].end.port_num = prev_port_num;
        test_links[1].end.node_id = 4;
        assert_eq!(one_link_per_terminus(&test_links), true);
    }
}
