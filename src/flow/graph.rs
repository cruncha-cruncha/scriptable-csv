use std::collections::HashSet;

use crate::{
    links::{
        link::{ContentDataType, Link, LinkPort},
        utils::Links,
    },
    nodes::{node::Node, utils::Nodes},
};

#[derive(Debug)]
pub struct Graph {
    nodes: Nodes,
    links: Links,
}

impl Graph {
    pub fn new(nodes: Nodes, links: Links) -> Self {
        Graph { nodes, links }
    }

    pub fn get_node(&self, node_id: u32) -> Option<&Node> {
        self.nodes.get(node_id)
    }

    pub fn must_get_node(&self, node_id: u32) -> &Node {
        match self.get_node(node_id) {
            Some(node) => node,
            None => panic!("Node not found in graph: {}", node_id),
        }
    }

    pub fn links_by_node(&self, node_id: u32) -> Vec<&Link> {
        self.links.by_node(node_id)
    }

    pub fn links_by_port(&self, link_port: &LinkPort) -> Vec<&Link> {
        self.links.by_port(link_port)
    }

    pub fn iter_links(&self) -> impl Iterator<Item = &Link> {
        self.links.into_iter()
    }

    pub fn iter_nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.into_iter()
    }
}

pub struct GraphHelpers {}

impl GraphHelpers {
    // returns a list of node_ids that are function nodes, linked to this node
    // the list is ordered from closest to furthest upstream (i.e. the first item is the closest function node upstream)
    pub fn get_upstream_function_nodes(graph: &Graph, node_id: u32) -> Vec<u32> {
        let mut already_visited: HashSet<u32> = HashSet::new();
        let mut upstream_functions: Vec<u32> = Vec::new();
        let mut candidate_nodes: Vec<u32> = vec![node_id];

        while candidate_nodes.len() > 0 {
            let mut next_candidate_nodes: Vec<u32> = Vec::new();

            for node_id in candidate_nodes.iter() {
                let incoming_control_links = graph
                    .links_by_node(*node_id)
                    .iter()
                    .filter(|link| {
                        link.end.node_id == *node_id
                            && link.content.data_type == ContentDataType::Code
                    })
                    .map(|link| *link)
                    .collect::<Vec<&Link>>();

                for link in incoming_control_links {
                    let start_node = link.start.node_id;
                    if already_visited.contains(&start_node) {
                        continue;
                    }
                    already_visited.insert(start_node);
                    upstream_functions.push(start_node);
                    next_candidate_nodes.push(start_node);
                }
            }

            candidate_nodes = next_candidate_nodes;
        }

        // upstream_functions.reverse();
        upstream_functions
    }
}
