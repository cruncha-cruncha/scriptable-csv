use crate::{
    flow::{csv_data::CsvData, execution::Executable, graph::Graph, scripting::{CanBuildScript, ScriptBuilder}, state::DataState},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType}, utils::LinkHelpers,
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::{ValidateNode, ValidationErr},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnSynthesize {
    pub info: NodeInfo,
    pub data: ColumnSynthesizeData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ColumnSynthesizeData {
    pub new_header: String,
    pub code: String,
}

// new_header = new column header
// code = a special function synth(row) => { ... return some_value; }
// where row is a python dict with all the data from each row
// this function is called for each row in the csv
// the new column is always added to the end of the csv

impl HasInfo for ColumnSynthesize {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl CanBuildScript for ColumnSynthesize {
    fn fn_name(&self) -> String {
        "synth".to_string()
    }
    fn fn_params(&self) -> Vec<String> {
        vec!["row".to_string()]
    }
    fn fn_code(&self) -> String {
        self.data.code.clone()
    }
}

impl HasPorts for ColumnSynthesize {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(
                self.info.id,
                1,
                PortType::Aggregator,
                ContentDataType::Code,
            ),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for ColumnSynthesize {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        // don't need this, as only one data input port!
        // LinkHelpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // any string is a valid column name (including an empty string)
        // no other validation needed right now
        Ok(())
    }
}

impl NodeTrait for ColumnSynthesize {}

impl Executable for ColumnSynthesize {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing ColumnSynthesize node {}", self.info.id);
        let input_port = self.must_get_link_port(0);
        let script_port = self.must_get_link_port(1);
        let output_port = self.must_get_link_port(2);

        let file = state.get_next_csv_data(&input_port);
        if file.is_none() {
            if state.all_queues_closed(&input_port) {
                state.close_queue(&output_port);
                return Ok(true);
            } else {
                return Ok(false);
            }
        }

        let mut script = match state.take_script(&script_port) {
            Some(s) => s,
            None => {
                let mut s = ScriptBuilder::new(self);
                s.add_all_upstream_code(self.info.id, state);
                s.compile().map_err(|e| e.to_string())?;
                s
            }
        };

        let file = file.unwrap();
        let mut new_headers = file.headers.clone();
        new_headers.push(self.data.new_header.clone());
        let mut out_csv = CsvData::new(&file.name, new_headers);

        for row in file.rows.iter() {
            let dict = script.must_dict(&file.headers, row.clone());
            let new_val = script.call::<String>(vec![dict]).map_err(|e| e.to_string())?;
            let mut new_row = row.clone();
            new_row.push(new_val);
            out_csv.add_row(new_row)?;
        }

        state.add_script(&script_port, script);
        state.add_csv_data(&output_port, out_csv);
        Ok(false)
    }
}

