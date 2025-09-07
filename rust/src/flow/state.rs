use crate::{
    flow::{
        csv_data::CsvData,
        graph::{Graph, GraphHelpers},
        link_queue::LinkQueue,
        scripting::ScriptBuilder,
    },
    links::link::{Link, LinkPort},
};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

#[derive(Debug)]
pub struct DataState<'a> {
    // the path to the config file, so we can read/write files relative to it
    config_path: &'a str,
    // graph is needed to find links when given a link port, and to find upstream function code
    graph: &'a Graph,
    // key = link port (assumed to be the start of a link), value = queue of files
    files: HashMap<LinkPort, LinkQueue<Rc<CsvData>>>,
    // We need to know what files have been read, and CsvData might get dropped / not exist in the first place
    // key = same as files
    file_names: HashMap<LinkPort, HashSet<String>>,
    // so scripts don't have to be compiled twice. key = link port (assumed to be the end of a link)
    scripts: HashMap<LinkPort, ScriptBuilder>,
}

impl<'a> DataState<'a> {
    pub fn new(config_path: &'a str, graph: &'a Graph) -> Self {
        DataState {
            config_path,
            graph,
            files: HashMap::new(),
            file_names: HashMap::new(),
            scripts: HashMap::new(),
        }
    }

    pub fn get_all_func_code(&self, node_id: u32) -> Vec<&String> {
        let mut out: Vec<&String> = Vec::new();
        let upstream_functions = GraphHelpers::get_upstream_function_nodes(self.graph, node_id);
        for func_id in upstream_functions.iter() {
            let node = self.graph.must_get_node(*func_id);

            let node = match node {
                crate::nodes::node::Node::InputFunction(f) => f,
                _ => {
                    debug_assert!(false, "Expected function node, found {:?}", node);
                    continue;
                }
            };

            out.push(&node.data.code);
        }
        out
    }

    // key is assumed to be the start of any number of links
    pub fn get_known_file_names(&self, key: &LinkPort) -> Option<&HashSet<String>> {
        self.file_names.get(key)
    }

    // key is treated like the start of a link, but this isn't verified in any meaningful way
    pub fn add_csv_data(&mut self, key: &LinkPort, data: CsvData) {
        if !self
            .file_names
            .entry(key.clone())
            .or_insert_with(HashSet::new)
            .insert(data.name.clone())
        {
            debug_assert!(
                false,
                "Data with name {} already exists for port {:?}",
                data.name, key
            );
        }

        if let Some(queue) = self.files.get_mut(key) {
            queue.insert(data.into());
        } else {
            self.init_queue(key).insert(data.into());
        }
    }

    fn init_queue(&mut self, key: &LinkPort) -> &mut LinkQueue<Rc<CsvData>> {
        if self.files.contains_key(key) {
            return self.files.get_mut(key).expect("Key was just checked to exist");
        }

        let pointers = self
            .graph
            .links_by_port(key)
            .iter()
            .filter(|link| link.start == *key)
            .map(|link| link.end.clone())
            .collect::<Vec<_>>();

        // a queue with no pointers is valid and useful for tracking open/close
        // but data inserted into it will be silently dropped

        let queue: LinkQueue<Rc<CsvData>> = LinkQueue::new(pointers);
        self.files.insert(key.clone(), queue);
        self.files.get_mut(key).expect("Key was just inserted")
    }

    // key is assumed to be the end of any number of links (aka a data aggregator port)
    // returns all data in all the queues, used by row_aggregate nodes
    pub fn get_all_next_csv_data(&mut self, key: &LinkPort) -> Vec<Rc<CsvData>> {
        let link_starts = self
            .graph
            .links_by_port(key)
            .iter()
            .filter(|link| link.end == *key)
            .map(|link| &link.start)
            .collect::<Vec<_>>();

        if link_starts.is_empty() {
            return Vec::new();
        }

        let mut out: Vec<Rc<CsvData>> = Vec::new();
        for (port, queue) in self.files.iter_mut() {
            if !link_starts.contains(&port) {
                continue;
            }

            while let Some(data) = queue.get_next(key) {
                out.push(data.clone());
            }
        }

        out
    }

    // key is assumed to be the end of zero or one links (aka a data terminus port)
    // will panic if more than one link found
    pub fn get_next_csv_data(&mut self, key: &LinkPort) -> Option<Rc<CsvData>> {
        let mut link_starts = self
            .graph
            .links_by_port(key)
            .iter()
            .filter(|link| link.end == *key)
            .map(|link| &link.start)
            .collect::<Vec<_>>();

        if link_starts.is_empty() {
            return None;
        }

        debug_assert!(
            link_starts.len() == 1,
            "get_next_csv_data called on port {:?} with multiple incoming links: {:?}",
            key,
            link_starts
        );

        let link_start = link_starts.pop().unwrap();

        for (port, queue) in self.files.iter_mut() {
            if link_start != port {
                continue;
            } else if let Some(data) = queue.get_next(key) {
                return Some(data.clone());
            } else {
                break;
            }
        }

        None
    }

    // key is assumed to be the end of zero or one links
    // this method is used when a node has two or more links, but not all the data is ready
    // so it reads some of the data in (updating the LinkQueue's pointer), but doesn't actually process the data
    // also used by nodes which have a single shot input and a multi shot input, and every multi is matched with the same single
    pub fn unread_csv_data(&mut self, key: &LinkPort) {
        let mut link_starts = self
            .graph
            .links_by_port(key)
            .iter()
            .filter(|link| link.end == *key)
            .map(|link| &link.start)
            .collect::<Vec<_>>();

        if link_starts.is_empty() {
            return;
        }

        debug_assert!(
            link_starts.len() == 1,
            "unread_csv_data called on port {:?} with multiple incoming links: {:?}",
            key,
            link_starts
        );

        let link_start = link_starts.pop().unwrap();

        for (port, queue) in self.files.iter_mut() {
            if link_start != port {
                continue;
            }
            queue.unread(key);
            break;
        }
    }

    // key is assumed to be the end of any number of links
    // used by row_aggregate nodes, in conjunction with get_all_csv_data
    pub fn unread_all_csv_data(&mut self, key: &LinkPort) {
        let link_starts = self
            .graph
            .links_by_port(key)
            .iter()
            .filter(|link| link.end == *key)
            .map(|link| &link.start)
            .collect::<Vec<_>>();

        if link_starts.is_empty() {
            return;
        }

        for (port, queue) in self.files.iter_mut() {
            if !link_starts.contains(&port) {
                continue;
            }
            while queue.unread(key) {}
        }
    }

    // key is assumed to be the end of any number of links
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
                // Importantly, we can only get here if a link exists, so ports with no incoming links will not see an open queue.
                return false;
            }
        }

        true
    }

    // key is assumed to be the start of exactly one link, with a queue
    pub fn close_queue(&mut self, key: &LinkPort) {
        if let Some(queue) = self.files.get_mut(key) {
            queue.close();
        } else {
            log::trace!(
                "No queue found for port: {:?}, creating a new one and immediately closing",
                key
            );
            self.init_queue(key).close();
        }
    }

    // cleans up old CsvData from all queues, but importantly does not remove the queues themselves:
    // queues are assumed to be open if they don't exist, so keep them here to be sure about when they're closed
    // keeping queues around could be refactored, as it gets inefficient as the program continues; code in this struct often loops through all queues.
    // also removes scripts if their node is no longer active
    // is safe to call at any time
    pub fn clean(&mut self, active_nodes: &[u32]) {
        // remove unused scripts
        self.scripts
            .retain(|port, _| active_nodes.contains(&port.node_id));

        // drop unneeded files from queues
        for queue in self.files.values_mut() {
            queue.clean();
        }

        // find 'memory leaks' (aka files that will never be read)
        #[cfg(debug_assertions)]
        {
            let mut non_zero_pointers = Vec::new();
            for (_, queue) in self.files.iter() {
                let pointers = queue.get_pointers();
                for (port, pointer) in pointers.iter() {
                    if *pointer > 0 {
                        non_zero_pointers.push((port.clone(), *pointer));
                    }
                }
            }
            let mut found_leak = false;
            for (link, pointer) in non_zero_pointers.iter() {
                if !active_nodes.contains(&link.node_id) {
                    log::error!("Memory leak detected: {:?}", (link, pointer));
                    found_leak = true;
                }
            }
            if found_leak {
                debug_assert!(false, "Memory leak detected in DataState: some queues have non-zero pointers for nodes that are no longer active.");
            }
        }
    }

    // key is assumed to be the end of any number of links
    pub fn all_links_single(&self, key: &LinkPort) -> bool {
        let links: Vec<&Link> = self
            .graph
            .links_by_port(key)
            .iter()
            .filter(|link| link.end == *key)
            .map(|l| *l)
            .collect::<Vec<_>>();

        for link in links.iter() {
            if link.content.multi_shot {
                return false;
            }
        }

        true
    }

    // does this port have any links attached to it?
    // key is assumed to be start OR end of a link
    pub fn has_link(&self, key: &LinkPort) -> bool {
        self.graph.links_by_port(key).len() > 0
    }

    // how many times has add_csv_data been called?
    // assumes file names are unique per linkport
    pub fn insertions_count(&self) -> usize {
        self.file_names.iter().map(|(_, names)| names.len()).sum()
    }

    pub fn add_script(&mut self, key: &LinkPort, function: ScriptBuilder) -> bool {
        self.scripts.insert(key.clone(), function).is_none()
    }

    pub fn take_script(&mut self, key: &LinkPort) -> Option<ScriptBuilder> {
        self.scripts.remove(key)
    }

    pub fn get_config_path(&self) -> String {
        self.config_path.to_string()
    }
}
