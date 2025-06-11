use std::collections::{HashMap, HashSet};

use crate::setup::{Link::{ContentDataType, Link, PortType}, Node::Node};
pub struct Graph<'a> {
    node_lookup: HashMap<u32, &'a Node>,
    links: Vec<&'a Link>,
}

impl<'a> Graph<'a> {
    pub fn new(nodes: &'a [Node], links: &'a [Link]) -> Self {
        let node_lookup = nodes.iter().map(|n| (n.id(), n)).collect();
        Graph {
            node_lookup,
            links: links.iter().collect(),
        }
    }

    pub fn get_node(&self, node_id: u32) -> Option<&'a Node> {
        self.node_lookup.get(&node_id).copied()
    }

    pub fn get_incoming_data_links(&self, node_id: u32) -> Vec<&'a Link> {
        self.links
            .iter()
            .filter(|link| link.end.node_id == node_id && link.content.data_type == ContentDataType::Data)
            .cloned()
            .collect()
    }

    pub fn port_has_link(&self, node_id: u32, port_type: PortType, port_num: &str) -> bool {
        self.links.iter().any(|link| {
            (link.end.node_id == node_id
                && link.end.port_type == port_type
                && link.end.port_num == port_num)
            || (link.start.node_id == node_id
                && link.start.port_type == port_type
                && link.start.port_num == port_num)
        })
    }

    pub fn get_outgoing_data_links(&self, node_id: u32) -> Vec<&'a Link> {
        self.links
            .iter()
            .filter(|link| link.start.node_id == node_id && link.content.data_type == ContentDataType::Data)
            .cloned()
            .collect()
    }

    pub fn get_upstream_functions(&self, node_id: u32) -> Vec<u32> {
        let incoming_links: HashMap<u32, Vec<&Link>> =
            self.links
                .iter()
                .fold(HashMap::<u32, Vec<&Link>>::new(), |mut acc, link| {
                    acc.entry(link.end.node_id).or_default().push(link);
                    acc
                });

        let mut upstream_functions: Vec<u32> = Vec::new();
        let mut candidate_nodes: Vec<u32> = vec![node_id];

        while candidate_nodes.len() > 0 {
            let mut next_candidate_nodes: Vec<u32> = Vec::new();

            for node_id in candidate_nodes.iter() {
                if let Some(links) = incoming_links.get(node_id) {
                    for link in links {
                        if link.content.data_type == ContentDataType::Control {
                            upstream_functions.push(link.end.node_id);
                            next_candidate_nodes.push(link.end.node_id);
                        }
                    }
                }
            }

            candidate_nodes = next_candidate_nodes;
        }

        upstream_functions.reverse();
        upstream_functions
    }
}
