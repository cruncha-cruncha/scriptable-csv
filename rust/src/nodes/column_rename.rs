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
pub struct ColumnRename {
    pub info: NodeInfo,
    pub data: EmptyStruct,
}

// terminus 0 is eventual data output
// terminus 1 defines the headers
// so if 0 is A, B, C and 1 is D, E, F then output is D, E, F
// if 0 is A, B, C and 1 is A, D, C then output is A, D, C
// they must have the same number of columns

impl HasInfo for ColumnRename {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnRename {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::OneShot, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnRename {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // nothing else to validate right now
        Ok(())
    }
}

impl NodeTrait for ColumnRename {}

impl Executable for ColumnRename {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing ColumnRename node {}", self.info.id);
        let data_port = self.must_get_link_port(0);
        let rename_port = self.must_get_link_port(1);
        let output_port = self.must_get_link_port(2);

        let data_file = state.get_next_csv_data(&data_port);
        let rename_file = state.get_next_csv_data(&rename_port);
        let all_closed =
            state.all_queues_closed(&data_port) && state.all_queues_closed(&rename_port);
        if data_file.is_none() && all_closed {
            state.close_queue(&output_port);
            return Ok(true);
        } else if data_file.is_some() && rename_file.is_none() {
            state.unread_csv_data(&data_port);
            return Ok(false);
        } else if data_file.is_none() && rename_file.is_some() {
            state.unread_csv_data(&rename_port);
            return Ok(false);
        } else if data_file.is_none() && rename_file.is_none() {
            return Ok(false);
        }

        // data_file is some and rename_file is some, ready to proceed
        let data_file = data_file.unwrap();
        let rename_file = rename_file.unwrap();

        if data_file.headers.len() != rename_file.headers.len() {
            return Err(format!(
                "ColumnRename node {} received data file with {} headers and rename file with {} headers: {:?} and {:?}",
                self.info.id,
                data_file.headers.len(),
                rename_file.headers.len(),
                data_file,
                rename_file
            ));
        }

        let mut out_csv = CsvData::new(&data_file.name, rename_file.headers.clone());

        for row in data_file.rows.iter() {
            out_csv.add_row(row.to_vec())?;
        }

        ExecutionHelpers::unread_single_iff_multi(state, &data_port, &rename_port);

        state.add_csv_data(&output_port, out_csv);
        Ok(false)
    }
}
