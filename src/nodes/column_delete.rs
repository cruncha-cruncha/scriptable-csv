use crate::{
    flow::{csv_data::CsvData, execution::{Executable, ExecutionHelpers}, graph::Graph, state::DataState},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType}, utils::LinkHelpers,
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnDelete {
    pub info: NodeInfo,
    pub data: ColumnDeleteData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnDeleteData {
    pub invert: bool,
}

// terminus 0 is the eventual output csv
// terminus 1 is the columns to delete
// if `invert` is true, then terminus 1 is the columns to keep
// column order is maintained
// so if termins 0 has headers A, B, C, D
// and terminus 1 has headers B, A, E
// and "invert" is false,
// then the output csv will have headers C, D
// if `invert` is true,
// then the output csv will have headers A, B
// the first duplicate is deleted
// so if input is A, A, B, C and to delete is A, B then output is A, C
// if input is A, A, B, C and to delete is A, A then output is B, C

impl HasInfo for ColumnDelete {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for ColumnDelete {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::OneShot, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnDelete {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // nothing else to validate right now
        Ok(())
    }
}

impl NodeTrait for ColumnDelete {}

impl Executable for ColumnDelete {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        let data_port = self.must_get_link_port(0);
        let delete_port = self.must_get_link_port(1);
        let output_port = self.must_get_link_port(2);

        let (data_file, delete_file) = match ExecutionHelpers::prep_standard_triple_port(
            state,
            &data_port,
            &delete_port,
            &output_port,
        ) {
            (Some(done), _, _) => return Ok(done),
            (None, Some(d), Some(c)) => (d, c),
            _ => unreachable!(),
        };

        let new_headers = data_file.headers.iter().filter(|header| {
            let should_keep = !delete_file.headers.contains(header);
            (should_keep && !self.data.invert) || (!should_keep && self.data.invert)
        }).cloned().collect::<Vec<_>>();

        let mut out_csv = CsvData::new(&data_file.name, new_headers.clone());

        for row in data_file.rows.iter() {
            let mut new_row: Vec<String> = Vec::new();
            for header in new_headers.iter() {
                let index = data_file.must_get_header_index(header);
                new_row.push(row[index].clone());
            }
            out_csv.add_row(new_row)?;
        }

        ExecutionHelpers::unread_single_if_multi(state, &data_port, &delete_port);

        state.add_csv_data(&output_port, out_csv);
        Ok(false)
    }
}
