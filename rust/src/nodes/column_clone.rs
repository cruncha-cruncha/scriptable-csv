use crate::{
    flow::{csv_data::CsvData, execution::{Executable, ExecutionHelpers}, graph::Graph, state::DataState},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
        utils::LinkHelpers,
    },
    nodes::{
        node::{HasInfo, NodeInfo, NodeTrait},
        utils::EmptyStruct,
    },
    setup::validate::{ValidateNode, ValidationErr},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnClone {
    pub info: NodeInfo,
    pub data: EmptyStruct,
}

// terminus 0 = the output csv
// terminus 1 = the csv with header columns that will be cloned
// cloned headers will be suffixed with "_clone", appear in sort order of original headers, and be appended to the back
// so if terminus 0 has headers A, B, C
// and terminus 1 has headers B, D, A
// then the output csv will have headers A, B, C, A_clone, B_clone
// duplicates are respected, but will clone the first instance of the header
// so if terminus 0 has headers A(00), A(01)
// and terminus 1 has headers A(10), A(11)
// then the output csv will have headers A(00), A(01), A(00)_clone, A(00)_clone
// -> the column A(01) is not cloned

impl HasInfo for ColumnClone {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnClone {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::OneShot, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnClone {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // nothing else to validate right now
        Ok(())
    }
}

impl NodeTrait for ColumnClone {}

impl Executable for ColumnClone {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing ColumnClone node {}", self.info.id);
        let data_port = self.must_get_link_port(0);
        let clone_port = self.must_get_link_port(1);
        let output_port = self.must_get_link_port(2);

        let data_file = state.get_next_csv_data(&data_port);
        let clone_file = state.get_next_csv_data(&clone_port);
        let all_closed =
            state.all_queues_closed(&data_port) && state.all_queues_closed(&clone_port);
        if data_file.is_none() && all_closed {
            state.close_queue(&output_port);
            return Ok(true);
        } else if data_file.is_some() && clone_file.is_none() {
            state.unread_csv_data(&data_port);
            return Ok(false);
        } else if data_file.is_none() && clone_file.is_some() {
            state.unread_csv_data(&clone_port);
            return Ok(false);
        } else if data_file.is_none() && clone_file.is_none() {
            return Ok(false);
        }

        // data_file is some and clone_file is some, ready to proceed
        let data_file = data_file.unwrap();
        let clone_file = clone_file.unwrap();
        
        let mut to_clone: Vec<String> = Vec::new();
        for header in data_file.headers.iter() {
            if clone_file.headers.contains(header) {
                to_clone.push(header.clone());
            }
        }

        let new_headers: Vec<String> = data_file
            .headers
            .iter()
            .cloned()
            .chain(to_clone.iter().map(|h| format!("{}_clone", h)))
            .collect();

        let mut out_csv = CsvData::new(&data_file.name, new_headers);

        for row in data_file.rows.iter() {
            let mut new_row = row.to_vec();
            for header in to_clone.iter() {
                let index = data_file.must_get_header_index(header);
                new_row.push(row[index].clone());
            }
            out_csv.add_row(new_row)?;
        }

        ExecutionHelpers::unread_single_iff_multi(state, &data_port, &clone_port);

        state.add_csv_data(&output_port, out_csv);
        Ok(false)
    }
}
