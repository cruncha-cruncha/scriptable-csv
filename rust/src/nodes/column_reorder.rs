use crate::{
    flow::{
        csv_data::CsvData,
        execution::{Executable, ExecutionHelpers},
        graph::Graph,
        state::DataState,
    },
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
pub struct ColumnReorder {
    pub info: NodeInfo,
    pub data: EmptyStruct,
}

// terminus 0 is the eventual output csv
// terminus 1 is the columns to reorder
// any missing columns will be deleted!
// so if terminus 0 has headers A, B, C, D
// and terminus 1 has headers B, A, C
// then the output csv will have headers B, A, C
// execution will error if terminus 1 contains columns not found in terminus 0
// handles duplicates sequentially, so if terminus 0 is A(0), A(1), B
// and terminus 1 is A, B, A
// then output is A(0), B, A(1)

impl HasInfo for ColumnReorder {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnReorder {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::OneShot, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnReorder {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // nothing else to validate right now
        Ok(())
    }
}

impl NodeTrait for ColumnReorder {}

impl Executable for ColumnReorder {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing ColumnReorder node {}", self.info.id);
        let data_port = self.must_get_link_port(0);
        let reorder_port = self.must_get_link_port(1);
        let output_port = self.must_get_link_port(2);

        let data_file = state.get_next_csv_data(&data_port);
        let reorder_file = state.get_next_csv_data(&reorder_port);
        let all_closed =
            state.all_queues_closed(&data_port) && state.all_queues_closed(&reorder_port);
        if data_file.is_none() && all_closed {
            state.close_queue(&output_port);
            return Ok(true);
        } else if data_file.is_some() && reorder_file.is_none() {
            state.unread_csv_data(&data_port);
            return Ok(false);
        } else if data_file.is_none() && reorder_file.is_some() {
            state.unread_csv_data(&reorder_port);
            return Ok(false);
        } else if data_file.is_none() && reorder_file.is_none() {
            return Ok(false);
        }

        // data_file is some and reorder_file is some, ready to proceed
        let data_file = data_file.unwrap();
        let reorder_file = reorder_file.unwrap();

        let mut found: bool;
        let mut reorder: Vec<usize> = Vec::new();
        for new_header in reorder_file.headers.iter() {
            found = false;
            for (i, original) in data_file.headers.iter().enumerate() {
                if reorder.contains(&i) {
                    continue;
                }
                if new_header == original {
                    reorder.push(i);
                    found = true;
                    break;
                }
            }
            if !found {
                return Err(format!(
                    "Column '{}' not found in input data (or too many dupplicates)",
                    new_header
                ));
            }
        }

        let mut out_csv = CsvData::new(&data_file.name, reorder_file.headers.clone());

        for row in data_file.rows.iter() {
            let mut new_row: Vec<String> = Vec::new();
            for index in reorder.iter() {
                new_row.push(row[*index].clone());
            }
            out_csv.add_row(new_row)?;
        }

        ExecutionHelpers::unread_single_iff_multi(state, &data_port, &reorder_port);

        state.add_csv_data(&output_port, out_csv);
        Ok(false)
    }
}
