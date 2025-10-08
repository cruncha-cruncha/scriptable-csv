use crate::{
    flow::{csv_data::CsvData, execution::Executable, graph::Graph, state::DataState},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::{
        node::{HasInfo, NodeInfo, NodeTrait},
        utils::EmptyStruct,
    },
    setup::validate::{ValidateNode, ValidationErr, ValidationErrLocation},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct RowAppend {
    pub info: NodeInfo,
    pub data: EmptyStruct,
}

// first port is a terminus. The output name is from this file
// second port is an aggregator.
// everything in the second terminus is appended to the first terminus.
// this node waits until all queues/links going into the second terminus are closed, then pulls everything out of them on every pass, and unreads everything after every pass?
// rows are appended in effectively random order (the verticality of the nodes matters)
// all files must have the same headers: it's a runtime error if they don't

impl HasInfo for RowAppend {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for RowAppend {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Aggregator, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for RowAppend {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        let data_links = graph.links_by_port(&self.must_get_link_port(0));
        // let aggregator_links = graph.links_by_port(&self.must_get_link_port(1));
        let spawn_links = graph.links_by_port(&self.must_get_link_port(2));

        let multi_out = data_links.iter().any(|l| l.content.multi_shot);

        // if multi_out is true, then all outgoing data links must be multi-shot
        // if multi_out is false, then all outgoing data links must be single-shot
        if multi_out {
            for link in spawn_links {
                if !link.content.multi_shot {
                    return Err(ValidationErr { 
                        message: format!(
                        "RowAppend node ({}) has a multi-shot input link connected to it's data port, but has a non-multi-shot spawn link; if the data link is multi-shot, then the output will be multi-shot.",
                        self.info.id
                    ), location: ValidationErrLocation::Node {
                        node_id: self.info.id,
                    }});
                }
            }
        } else {
            for link in spawn_links {
                if link.content.multi_shot {
                    return Err(ValidationErr {
                        message: format!(
                        "RowAppend node ({}) does not have a multi-shot input link connected to the data port, but has a multi-shot spawn output link; output is only multi-shot if input data is multi-shot. Links connected to the aggregator port don't affect output type.",
                        self.info.id
                    ), location: ValidationErrLocation::Node {
                        node_id: self.info.id,
                    }});
                }
            }
        }

        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // nothing else to validate for now
        Ok(())
    }
}

impl NodeTrait for RowAppend {}

impl Executable for RowAppend {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing RowAppend node {}", self.info.id);
        let input_port = self.must_get_link_port(0);
        let agg_port = self.must_get_link_port(1);
        let output_port = self.must_get_link_port(2);

        let agg_closed = state.all_queues_closed(&agg_port);
        if !agg_closed {
            return Ok(false);
        }

        // NOTE: in general, nodes should read files as soon as possible to prevent memory leaks, because a node may call 'unread' at any time. 
        // Example:
        // node has a single and a multi input
        // node execs, produces some output, and unreads the single (otherwise the single might get dropped before next exec; multi could have more data but now we've lost the single!)
        // node execs again, no more multi data -> exits before reading single
        // uh oh! single will never drop (aka a memory leak)
        // Reading is low-cost, as we're just getting a reference to the underlying data. So always read first, drop later.

        let input_file = state.get_next_csv_data(&input_port);
        let agg_files = state.get_all_next_csv_data(&agg_port);
        let input_closed = state.all_queues_closed(&input_port);
        if input_file.is_none() {
            if input_closed {
                state.close_queue(&output_port);
                return Ok(true);
            } else {
                state.unread_csv_data(&input_port);
                state.unread_all_csv_data(&agg_port);
                return Ok(false);
            }
        }

        // input_file is_some and agg is closed (which means all possible data for agg is available): we're ready

        let input_file = input_file.unwrap();
        let mut csv_data = CsvData::new(&input_file.name, input_file.headers.clone());

        for file in agg_files {
            if file.headers != csv_data.headers {
                return Err(format!(
                    "Node {} ({:?}) has mismatched headers in aggregator port: {:?} vs {:?}",
                    self.info.id, self.info.genus, file.headers, csv_data.headers
                ));
            }

            for row in file.rows.iter() {
                csv_data.add_row(row.to_vec())?;
            }
        }

        state.add_csv_data(&output_port, csv_data);
        state.unread_all_csv_data(&agg_port);
        Ok(false)
    }
}
