use crate::{flow::graph::Graph, links::link::ContentDataType, nodes::node::NodeGenus};

pub fn build_execution_sequence(graph: &Graph) -> Vec<u32> {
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
            execution_order.push(*node_id);

            let outgoing_data_links = graph
                .links_by_node(*node_id)
                .iter()
                .filter(|link| {
                    link.content.data_type == ContentDataType::Data
                        && link.start.node_id == *node_id
                })
                .map(|link| link.end.node_id)
                .collect::<Vec<u32>>();

            next_candidate_nodes.extend(outgoing_data_links);
        }

        candidate_nodes = next_candidate_nodes;
        next_candidate_nodes = Vec::new();
    }

    return execution_order;
}
