use crate::{
    flow::{
        csv_data::CsvData,
        execution::Executable,
        graph::Graph,
        scripting::{CanBuildScript, ScriptBuilder},
        state::DataState,
    },
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
        utils::LinkHelpers,
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::ValidateNode,
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct RowFilter {
    pub info: NodeInfo,
    pub data: RowFilterData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowFilterData {
    pub code: String,
}

// code is expected to be function filter(row) => { ... return true/false; }
// is called once for each row in the csv (is essentially Array.filter)
// if a row returns true, it gets added to the csv that will be returned by port 2
// if a row returns false, it gets added to the csv that will be returned by port 3
// if a row returns nothing, it is treated as false
// both output files have the same name

impl HasInfo for RowFilter {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl CanBuildScript for RowFilter {
    fn fn_name(&self) -> String {
        "filter".to_string()
    }
    fn fn_params(&self) -> Vec<String> {
        vec!["row".to_string()]
    }
    fn fn_code(&self) -> String {
        self.data.code.clone()
    }
}

impl HasPorts for RowFilter {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(
                self.info.id,
                1,
                PortType::Aggregator,
                ContentDataType::Control,
            ),
            PortDescription::new(self.info.id, 2, PortType::Spawn, ContentDataType::Data), // matched
            PortDescription::new(self.info.id, 3, PortType::Spawn, ContentDataType::Data), // rejected
        ]
    }
}

impl ValidateNode for RowFilter {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        // don't need this, as only one data input port!
        // LinkHelpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), String> {
        // the code will either work or it won't lol
        Ok(())
    }
}

impl NodeTrait for RowFilter {}

impl Executable for RowFilter {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        let input_port = self.must_get_link_port(0);
        let accepted_port = self.must_get_link_port(2);
        let rejected_port = self.must_get_link_port(3);

        let all_closed = state.all_queues_closed(&input_port);
        let files = state.get_next_csv_data(&input_port);
        if files.is_empty() {
            if all_closed {
                state.close_queue(&accepted_port);
                state.close_queue(&rejected_port);
                return Ok(true);
            } else {
                return Ok(false);
            }
        }

        // Error executing node 1: syntax error: [string "src/flow/scripting.rs:52:14"]:1: <name> expected near '('

        let mut script = ScriptBuilder::new(self);
        script.add_all_upstream_code(self.info.id, state);
        script.compile().map_err(|e| e.to_string())?;

        for file in files {
            let mut accepted = CsvData::new(&file.name, file.headers.iter().cloned().collect());
            let mut rejected = CsvData::new(&file.name, file.headers.iter().cloned().collect());

            for row in file.rows.iter() {
                let table = script.row_as_table(&file.headers, row);
                let accept = script.call::<bool>(table).map_err(|e| e.to_string())?;
                if accept {
                    accepted.add_row(row.to_vec());
                } else {
                    rejected.add_row(row.to_vec());
                }
            }

            state.add_csv_data(&accepted_port, accepted);
            state.add_csv_data(&rejected_port, rejected);
        }

        Ok(false)
    }
}
