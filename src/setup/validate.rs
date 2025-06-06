use crate::setup::{
    Link::{ContentDataType, Link, PartialLink, PortType},
    Node::Node,
};
use std::collections::{HashMap, HashSet};

pub fn validate(nodes: &[Node], links: &[Link]) -> Result<(), Vec<String>> {
    let mut errors: Vec<String> = Vec::new();

    // every node must have a unique id
    match unique_node_ids(nodes) {
        Ok(_) => {}
        Err(e) => {
            // fatal
            return Err(e);
        }
    }

    // the start and end nodes of each link must exist
    match link_nodes_exist(nodes, links) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // each link must serve a distinct purpose
    match no_duplicate_links(links) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // terminus nodes can only have one link
    match one_link_per_terminus(links) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // every input function must have a unique name
    match unique_input_function_names(nodes) {
        Ok(_) => {}
        Err(e) => {
            errors.extend(e);
        }
    }

    // TODO: validate the content of input literals

    // graph must not have any cycles
    match no_cycles(nodes, links) {
        Ok(_) => {}
        Err(e) => {
            errors.push(e);
        }
    }

    for link in links {
        // start != end
        match link.validate_no_loop() {
            Ok(_) => {}
            Err(e) => {
                errors.push(e);
            }
        }

        // start -> end makes sense
        match link.validate_direction() {
            Ok(_) => {}
            Err(e) => {
                errors.push(e);
            }
        }
    }

    for node in nodes {
        let partial_links: Vec<PartialLink> = links
            .iter()
            .filter(|link| link.start.node_id == node.id() || link.end.node_id == node.id())
            .map(|link| link.to_partial(node.id()).unwrap())
            .collect();

        // link ports exist on this node
        match node.validate_ports(&partial_links) {
            Ok(_) => {}
            Err(e) => {
                errors.push(e);
            }
        }

        // multi-shot logic makes sense
        match node.validate_multi_shot(&partial_links) {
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

fn unique_node_ids(nodes: &[Node]) -> Result<(), Vec<String>> {
    let mut ids = std::collections::HashSet::new();
    let mut errors: Vec<String> = Vec::new();

    for node in nodes {
        if !ids.insert(node.id()) {
            errors.push(format!("Duplicate node ID found: {}", node.id()));
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn link_nodes_exist(nodes: &[Node], links: &[Link]) -> Result<(), Vec<String>> {
    let node_ids: std::collections::HashSet<u32> = nodes.iter().map(|node| node.id()).collect();
    let mut errors: Vec<String> = Vec::new();

    for link in links {
        if !node_ids.contains(&link.start.node_id) {
            errors.push(format!(
                "Link starts at unknown node ID: {}",
                link.start.node_id
            ));
        }

        if !node_ids.contains(&link.end.node_id) {
            errors.push(format!(
                "Link ends at unknown node ID: {}",
                link.end.node_id
            ));
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn no_duplicate_links(links: &[Link]) -> Result<(), Vec<String>> {
    let mut seen: HashSet<(u32, u32, &str, &str, PortType, PortType)> = HashSet::new();
    let mut errors: Vec<String> = Vec::new();

    for link in links {
        let key = (
            link.start.node_id,
            link.end.node_id,
            link.start.port_num.as_str(),
            link.end.port_num.as_str(),
            link.start.port_type,
            link.end.port_type,
        );
        if !seen.insert(key) {
            errors.push(format!(
                "Duplicate link found: {:?}, {}:{:?}:{} -> {}:{:?}:{}",
                link.content.data_type,
                link.start.node_id,
                link.start.port_type,
                link.start.port_num,
                link.end.node_id,
                link.end.port_type,
                link.end.port_num,
            ));
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn no_cycles(nodes: &[Node], links: &[Link]) -> Result<(), String> {
    let node_ids: std::collections::HashSet<u32> = nodes.iter().map(|node| node.id()).collect();
    let start_nodes: Vec<u32> = node_ids
        .difference(&links.iter().map(|link| link.end.node_id).collect())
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
            for link in links {
                if link.start.node_id == node_id {
                    investigating.push(link.end.node_id);
                }
            }
        }
    }

    Ok(())
}

fn one_link_per_terminus(links: &[Link]) -> Result<(), Vec<String>> {
    let mut terminus_counts: HashMap<(u32, ContentDataType, &str), u32> = HashMap::new();
    let mut errors: Vec<String> = Vec::new();

    for link in links {
        if link.end.port_type != PortType::Terminus {
            continue;
        }
        let key = (
            link.end.node_id,
            link.content.data_type,
            link.end.port_num.as_str(),
        );
        terminus_counts
            .entry(key)
            .and_modify(|v| *v += 1)
            .or_insert(1);
    }

    for (key, count) in terminus_counts.iter() {
        if *count > 1 {
            errors.push(format!(
                "Multiple links to terminus node {} with data type {:?} and port number {}",
                key.0, key.1, key.2
            ));
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

fn unique_input_function_names(nodes: &[Node]) -> Result<(), Vec<String>> {
    let mut names: HashSet<&str> = HashSet::new();
    let mut errors: Vec<String> = Vec::new();
    for node in nodes {
        if let Node::InputFunction(input_function) = node {
            let name = input_function.data.exposed.as_str();
            if name.is_empty() {
                continue;
            }

            if !names.insert(name) {
                errors.push(format!("Duplicate input function name found: {}", name));
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}

pub trait ValidateLink {
    fn validate_no_loop(&self) -> Result<(), String>;
    fn validate_direction(&self) -> Result<(), String>;
}
pub trait ValidateNode {
    fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String>;
    fn validate_multi_shot(&self, links: &[PartialLink]) -> Result<(), String>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_node_ids() {
        let mut test_nodes = vec![
            Node::ColumnNumber(crate::nodes::ColumnNumber::ColumnNumber {
                info: crate::setup::Node::NodeInfo {
                    id: 1,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    colour: String::new(),
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::EmptyStruct::new(),
            }),
            Node::ColumnNumber(crate::nodes::ColumnNumber::ColumnNumber {
                info: crate::setup::Node::NodeInfo {
                    id: 1,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    colour: String::new(),
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::EmptyStruct::new(),
            }),
        ];
        assert!(unique_node_ids(&test_nodes).is_err_and(|e| e.len() == 1));

        test_nodes.pop();
        assert_eq!(unique_node_ids(&test_nodes), Ok(()));

        test_nodes.push(Node::ColumnNumber(
            crate::nodes::ColumnNumber::ColumnNumber {
                info: crate::setup::Node::NodeInfo {
                    id: 2,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    colour: String::new(),
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::EmptyStruct::new(),
            },
        ));
        assert_eq!(unique_node_ids(&test_nodes), Ok(()));
    }

    #[test]
    fn unknown_link_nodes() {
        let test_nodes = vec![Node::ColumnNumber(
            crate::nodes::ColumnNumber::ColumnNumber {
                info: crate::setup::Node::NodeInfo {
                    id: 1,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    colour: String::new(),
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::EmptyStruct::new(),
            },
        )];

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
        assert!(link_nodes_exist(&test_nodes, &test_links).is_err_and(|e| e.len() == 1));

        test_links[0].end.node_id = 1;
        assert_eq!(link_nodes_exist(&test_nodes, &test_links), Ok(()));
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
        assert!(no_duplicate_links(&test_links).is_err_and(|e| e.len() == 1));

        test_links[1].end.port_num = String::from("1");
        assert_eq!(no_duplicate_links(&test_links), Ok(()));
    }

    #[test]
    fn cycles() {
        let test_nodes = vec![
            Node::ColumnNumber(crate::nodes::ColumnNumber::ColumnNumber {
                info: crate::setup::Node::NodeInfo {
                    id: 1,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    colour: String::new(),
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::EmptyStruct::new(),
            }),
            Node::ColumnNumber(crate::nodes::ColumnNumber::ColumnNumber {
                info: crate::setup::Node::NodeInfo {
                    id: 2,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    colour: String::new(),
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::EmptyStruct::new(),
            }),
            Node::ColumnNumber(crate::nodes::ColumnNumber::ColumnNumber {
                info: crate::setup::Node::NodeInfo {
                    id: 3,
                    genus: crate::setup::Node::NodeGenus::ColumnNumber,
                    colour: String::new(),
                    x: 0,
                    y: 0,
                },
                data: crate::setup::Node::EmptyStruct::new(),
            }),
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
        assert!(no_cycles(&test_nodes, &test_links).is_err());

        test_links.remove(2);
        assert_eq!(no_cycles(&test_nodes, &test_links), Ok(()));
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
        assert!(one_link_per_terminus(&test_links).is_err_and(|e| e.len() == 1));

        let prev_port_num = test_links[1].end.port_num.clone();
        test_links[1].end.port_num = String::from("1");
        assert_eq!(one_link_per_terminus(&test_links), Ok(()));

        test_links[1].end.port_num = prev_port_num;
        test_links[1].end.node_id = 4;
        assert_eq!(one_link_per_terminus(&test_links), Ok(()));
    }
}
