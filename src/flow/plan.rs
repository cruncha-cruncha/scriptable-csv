use std::collections::{HashMap, HashSet};

use crate::setup::{
    Link::{ContentDataType, Link},
    Node::{Node, NodeGenus},
};

pub fn build_execution_sequence(nodes: &[Node], links: &[Link]) -> Vec<u32> {
    let incoming_links = links
        .iter()
        .fold(HashMap::<u32, Vec<&Link>>::new(), |mut acc, link| {
            acc.entry(link.end.node_id).or_default().push(link);
            acc
        });

    let outgoing_links = links
        .iter()
        .fold(HashMap::<u32, Vec<&Link>>::new(), |mut acc, link| {
            acc.entry(link.start.node_id).or_default().push(link);
            acc
        });

    let mut execution_order: Vec<u32> = Vec::new();
    let mut known_link_starts: HashSet<String> = HashSet::new();
    let mut candidate_nodes: Vec<u32> = Vec::new();

    for node in nodes {
        match node.genus() {
            NodeGenus::InputFile | NodeGenus::InputLiteral => {
                execution_order.push(node.id());
                for link in outgoing_links.get(&node.id()).unwrap_or(&Vec::new()) {
                    if link.content.data_type == ContentDataType::Data {
                        known_link_starts.insert(link.start.id());
                        candidate_nodes.push(link.end.node_id);
                    }
                }
            }
            _ => {}
        }
    }

    let mut next_candidate_nodes: Vec<u32> = Vec::new();

    loop {
        if candidate_nodes.is_empty() {
            break;
        }

        for node_id in candidate_nodes.iter() {
            for link in incoming_links.get(node_id).unwrap_or(&Vec::new()) {
                if link.content.data_type == ContentDataType::Data {
                    if !known_link_starts.contains(&link.start.id()) {
                        continue;
                    }
                }
            }

            execution_order.push(*node_id);
            for link in outgoing_links.get(&node_id).unwrap_or(&Vec::new()) {
                if link.content.data_type == ContentDataType::Data {
                    known_link_starts.insert(link.start.id());
                    next_candidate_nodes.push(link.end.node_id);
                }
            }
        }

        candidate_nodes = next_candidate_nodes;
        next_candidate_nodes = Vec::new();
    }

    return execution_order;
}

pub fn get_upstream_functions(node_id: u32, links: &[Link]) -> Vec<u32> {
    let incoming_links: HashMap<u32, Vec<&Link>>  = links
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

    upstream_functions
}

pub struct ContextBuilder {
    // context: boa_engine::Context,
    pub funcs: Vec<String>,
    pub nodes: Vec<String>,
}

impl ContextBuilder {
    pub fn new() -> Self {
        ContextBuilder {
            funcs: Vec::new(),
            nodes: Vec::new(),
        }
    }

    pub fn add_code(&mut self, code: &str) {
        unimplemented!()
    }

    pub fn execute(&mut self, code: &str) {
        unimplemented!()
    }
}

pub trait AddContext {
    fn add_context(
        &self,
        builder: &mut ContextBuilder,
        links: &[Link],
    );
}
