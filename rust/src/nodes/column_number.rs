use crate::{
    flow::{csv_data::CsvData, execution::Executable, graph::Graph, state::DataState},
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
pub struct ColumnNumber {
    pub info: NodeInfo,
    pub data: EmptyStruct,
}

// adds a new column called "number" to the csv
// it is always the leftmost column
// it's values are 1 for the first row, 2 for the second row, etc.
// so if input file has headers A, B, C
// output will have headers number, A, B, C
// if input is number, A, B, C then output is number, number, A, B, C

impl HasInfo for ColumnNumber {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnNumber {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnNumber {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        // don't need this, as only one data input port!
        // LinkHelpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // nothing else to validate right now
        Ok(())
    }
}

impl NodeTrait for ColumnNumber {}

impl Executable for ColumnNumber {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing ColumnNumber node {}", self.info.id);
        let input_port = self.must_get_link_port(0);
        let output_port = self.must_get_link_port(1);

        let input_file = state.get_next_csv_data(&input_port);

        if input_file.is_none() {
            if state.all_queues_closed(&input_port) {
                state.close_queue(&output_port);
                return Ok(true);
            } else {
                return Ok(false);
            }
        }
        let input_file = input_file.unwrap();

        let mut new_headers = input_file.headers.clone();
        new_headers.insert(0, "number".into());
        let mut out_csv = CsvData::new(&input_file.name, new_headers);

        for (i, row) in input_file.rows.iter().enumerate() {
            let mut new_row = vec![(i + 1).to_string()];
            new_row.extend(row.clone());
            out_csv.rows.push(new_row);
        }

        state.add_csv_data(&output_port, out_csv);
        Ok(false)
    }
}
