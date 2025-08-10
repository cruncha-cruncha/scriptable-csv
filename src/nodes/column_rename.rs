use crate::{
    flow::{csv_data::CsvData, execution::Executable, graph::Graph, state::DataState},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
        utils::LinkHelpers,
    },
    nodes::{node::{HasInfo, NodeInfo, NodeTrait}, utils::EmptyStruct},
    setup::validate::ValidateNode,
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
            PortDescription::new(self.info.id, 1, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnRename {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        LinkHelpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // nothing else to validate right now
        Ok(())
    }
}

impl NodeTrait for ColumnRename {}

impl Executable for ColumnRename {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        let data_port = self.must_get_link_port(0);
        let rename_port = self.must_get_link_port(1);
        let output_port = self.must_get_link_port(2);

        let all_closed =
            state.all_queues_closed(&data_port) && state.all_queues_closed(&rename_port);
        let data_file = state.get_next_csv_data(&data_port);
        let rename_file = state.get_next_csv_data(&rename_port);

        if all_closed && data_file.is_none() {
            // no more data, don't unread anything
            state.close_queue(&output_port);
            return Ok(true);
        }

        if data_file.is_none() || rename_file.is_none() {
            // try again next time
            state.unread_csv_data(false, &data_port);
            state.unread_csv_data(false, &rename_port);
            return Ok(false);
        }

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

        let mut out_csv = CsvData::new(
            &data_file.name,
            rename_file.headers.iter().cloned().collect(),
        );

        for row in data_file.rows.iter() {
            out_csv.add_row(row.to_vec());
        }

        // if data or rename is multi_shot, it means that the other is single_shot
        // we want to keep re-using the single_shot data; 'unread' it so it's not dropped
        let data_single = state.all_links_single(&data_port);
        let rename_single = state.all_links_single(&rename_port);
        if !data_single || !rename_single {
            state.unread_csv_data(true, &data_port);
            state.unread_csv_data(true, &rename_port);
        }

        state.add_csv_data(&output_port, out_csv);
        Ok(false)
    }
}
