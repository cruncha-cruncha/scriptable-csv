use std::collections::VecDeque;

use crate::{flow::{ graph::Graph, state::DataState}, nodes::node::HasInfo};

pub struct ExecutionQueue {
    pops: u32,
    nodes: VecDeque<u32>,
}

impl ExecutionQueue {
    pub fn build(graph: &Graph) -> Self {
        let nodes = ExecutionQueue::sort_nodes_vertically(graph).into();
        ExecutionQueue { pops: 0, nodes }
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn pop(&mut self) -> Option<u32> {
        self.pops += 1;
        self.nodes.pop_front()
    }

    pub fn push(&mut self, node_id: u32) {
        self.nodes.push_back(node_id);
    }

    #[allow(dead_code)]
    pub fn contains(&self, node_id: u32) -> bool {
        self.nodes.contains(&node_id)
    }

    #[allow(dead_code)]
    pub fn pop_count(&self) -> u32 {
        self.pops
    }

    pub fn sort_nodes_vertically(graph: &Graph) -> Vec<u32> {
        let mut info = graph
            .iter_nodes()
            .map(|node| VerticalNodeInfo {
                node_id: node.id(),
                vertical: node.get_info().y,
            })
            .collect::<Vec<_>>();

        info.sort_by_key(|a| a.vertical);

        info.iter().map(|info| info.node_id).collect::<Vec<_>>()
    }
}

struct VerticalNodeInfo {
    node_id: u32,
    vertical: u32,
}

pub trait Executable {
    // Ok(true) -> no more processing is needed, this node is done
    // Ok(false) -> more processing is needed, add me to the execution queue
    // Err(String) -> an error occurred, please quit
    fn exec(&self, state: &mut DataState) -> Result<bool, String>;
}
