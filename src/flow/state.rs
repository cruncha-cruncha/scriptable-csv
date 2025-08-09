use core::panic;
use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

use crate::{
    flow::{
        csv_data::CsvData,
        graph::{Graph, GraphHelpers},
        link_queue::LinkQueue,
    },
    links::link::LinkPort,
};

pub struct DataState<'a> {
    // graph is needed to find links when given a link port, and to find upstream function code
    graph: &'a Graph,
    // key = link port (assumed to be the start of a link), value = queue of files
    files: HashMap<LinkPort, LinkQueue<CsvData>>,
    // We need to know what files have been read, and CsvData might get dropped / not exist in the first place
    file_names: HashMap<LinkPort, HashSet<String>>,
}

impl<'a> DataState<'a> {
    pub fn new(graph: &'a Graph) -> Self {
        DataState {
            graph,
            files: HashMap::new(),
            file_names: HashMap::new(),
        }
    }

    pub fn get_all_func_code(&self, node_id: u32) -> Vec<&String> {
        let mut out: Vec<&String> = Vec::new();
        let upstream_functions = GraphHelpers::get_upstream_function_nodes(self.graph, node_id);
        for func_id in upstream_functions.iter() {
            let node = match self.graph.get_node(*func_id) {
                Some(n) => n,
                None => panic!("Node not found: {}", func_id),
            };

            let node = match node {
                crate::nodes::node::Node::InputFunction(f) => f,
                _ => panic!("Expected function node, found {:?}", node),
            };

            out.push(&node.data.code);
        }
        out
    }

    // key is assumed to be the start of one or more links
    pub fn get_file_names(&self, key: &LinkPort) -> Option<&HashSet<String>> {
        self.file_names.get(key)
    }

    // key is assumed to be the start of one or more links
    pub fn add_csv_data(&mut self, key: &LinkPort, data: CsvData) {
        self.file_names
            .entry(key.clone())
            .or_insert_with(HashSet::new)
            .insert(data.name.clone());

        if let Some(queue) = self.files.get_mut(key) {
            queue.insert(data);
        } else {
            let pointers = self
                .graph
                .links_by_port(key)
                .iter()
                .filter(|link| link.start == *key)
                .map(|link| link.end.clone())
                .collect::<Vec<_>>();

            if pointers.is_empty() {
                // fail silently if there are no outgoing links from this port: the data will never be used
                return;
            }

            let mut queue: LinkQueue<CsvData> = LinkQueue::new(pointers);
            queue.insert(data);
            self.files.insert(key.clone(), queue);
        }
    }

    // key is assumed to be the end of one or more links
    pub fn get_next_csv_data(&mut self, key: &LinkPort) -> Vec<&CsvData> {
        let link_starts = self
            .graph
            .links_by_port(key)
            .iter()
            .filter(|link| link.end == *key)
            .map(|link| link.start.clone())
            .collect::<Vec<_>>();

        let mut out: Vec<&CsvData> = Vec::new();
        for (port, queue) in self.files.iter_mut() {
            if !link_starts.contains(port) {
                continue;
            }
            if let Some(data) = queue.get_next(key) {
                out.push(data);
            }
        }

        out
    }

    // key is assumed to be the end of one or more links
    pub fn all_queues_closed(&self, key: &LinkPort) -> bool {
        let link_starts = self
            .graph
            .links_by_port(key)
            .iter()
            .filter(|link| link.end == *key)
            .map(|link| link.start.clone())
            .collect::<Vec<_>>();

        for port in link_starts.iter() {
            if let Some(queue) = self.files.get(port) {
                if !queue.is_closed() {
                    return false;
                }
            } else {
                // Queues are only created when data is first written to them (they are created on demand).
                // So assume that if no queue exists, it's still open because data will be coming in the future.
                return false;
            }
        }

        true
    }

    // key is assumed to be the start of one or more links
    pub fn close_queue(&mut self, key: &LinkPort) {
        if let Some(queue) = self.files.get_mut(key) {
            queue.close();
        } else {
            panic!("No queue found for port: {:?}", key);
        }
    }

    // cleans up old CsvData from all queues, but importantly does not remove the queues themselves: queues are assumed to be open if they don't exist, so keep them here to be sure about when they're closed
    // is safe to call at any time
    pub fn clean_queues(&mut self) {
        for queue in self.files.values_mut() {
            queue.clean();
        }
    }
}
