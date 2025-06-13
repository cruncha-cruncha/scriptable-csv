use std::collections::HashSet;

use crate::{flow::graph::Graph, links::link::{ContentDataType, Link, LinkPort}, nodes::node::NodeGenus};

pub fn build_execution_sequence(graph: &Graph) -> Vec<u32> {
    let mut output_data: HashSet<String> = HashSet::new();
    let mut candidate_nodes: Vec<u32> = Vec::new();
    let mut execution_order: Vec<u32> = Vec::new();

    for node in graph.iter_nodes() {
        match node.genus() {
            NodeGenus::InputFile | NodeGenus::InputLiteral => {
                candidate_nodes.push(node.id());
            }
            _ => {}
        }
    }

    let mut next_candidate_nodes: Vec<u32> = Vec::new();

    while candidate_nodes.len() > 0 {
        for node_id in candidate_nodes.iter() {
            let incoming_link_ports = graph
                .links_by_node(*node_id)
                .iter()
                .filter(|link| {
                    link.content.data_type == ContentDataType::Data
                        && link.end.node_id == *node_id
                })
                .map(|link| &link.start)
                .collect::<Vec<&LinkPort>>();

            let mut all_links_satisfied = true;
            for link_port in incoming_link_ports.iter() {
                if !output_data.contains(&link_port.key()) {
                    all_links_satisfied = false;
                    break;
                }
            }

            if !all_links_satisfied {
                continue;
            }

            execution_order.push(*node_id);

            let outgoing_data_links = graph
                .links_by_node(*node_id)
                .iter()
                .filter(|link| {
                    link.content.data_type == ContentDataType::Data
                        && link.start.node_id == *node_id
                })
                .map(|link| *link)
                .collect::<Vec<&Link>>();
            
            for link in outgoing_data_links.iter() {
                output_data.insert(link.start.key());
                next_candidate_nodes.push(link.end.node_id);
            }
        }

        candidate_nodes = next_candidate_nodes;
        next_candidate_nodes = Vec::new();
    }

    return execution_order;
}
