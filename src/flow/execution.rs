use std::{collections::VecDeque, rc::Rc};

use crate::{
    flow::{csv_data::CsvData, graph::Graph, state::DataState},
    links::link::LinkPort,
    nodes::node::HasInfo,
};

pub struct ExecutionQueue {
    pops: usize,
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

    pub fn pop_count(&self) -> usize {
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

pub struct ExecutionHelpers {}

impl ExecutionHelpers {
    // often data is multi_shot and we want to keep re-using some single_shot file; 'unread' it so it's not dropped
    pub fn unread_single_iff_multi(
        state: &mut DataState,
        maybe_multi: &LinkPort,
        maybe_single: &LinkPort,
    ) {
        let some_multi = !state.all_links_single(maybe_multi);
        let all_single = state.all_links_single(maybe_single);
        if some_multi && all_single {
            state.unread_csv_data(maybe_single);
        }
    }

    pub fn prep_standard_triple_port(
        state: &mut DataState,
        data_port: &LinkPort,
        modifier_port: &LinkPort,
        output_port: &LinkPort,
    ) -> (Option<bool>, Option<Rc<CsvData>>, Option<Rc<CsvData>>) {
        let all_closed =
            state.all_queues_closed(&data_port) && state.all_queues_closed(&modifier_port);
        let data_file = state.get_next_csv_data(&data_port);
        let modifier_file = state.get_next_csv_data(&modifier_port);

        if all_closed && data_file.is_none() {
            // no more data, don't unread anything
            state.close_queue(&output_port);
            return (Some(true), None, None);
        }

        if data_file.is_none() || modifier_file.is_none() {
            // try again next time
            state.unread_csv_data(&data_port);
            state.unread_csv_data(&modifier_port);
            return (Some(false), None, None);
        }

        (None, Some(data_file.unwrap()), Some(modifier_file.unwrap()))
    }
}
