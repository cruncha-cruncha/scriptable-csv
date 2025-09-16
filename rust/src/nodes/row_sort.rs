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
pub struct RowSort {
    pub info: NodeInfo,
    pub data: RowSortData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowSortData {
    pub code: String,
}

// aka the body in Array.sort((r1, r2) => { ... })
// expects an integer to be returned:
// A negative value indicates that r1 should come before r2.
// A positive value indicates that r1 should come after r2.
// Zero or NaN indicates that r1 and r2 are considered equal.
// sort is stable (I hope?)

impl HasInfo for RowSort {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl CanBuildScript for RowSort {
    fn fn_name(&self) -> String {
        "sort".to_string()
    }
    fn fn_params(&self) -> Vec<String> {
        vec!["row_1".to_string(), "row_2".to_string()]
    }
    fn fn_code(&self) -> String {
        self.data.code.clone()
    }
}

impl HasPorts for RowSort {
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

impl ValidateNode for RowSort {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // the code will either work or it won't lol
        Ok(())
    }
}

impl NodeTrait for RowSort {}

impl Executable for RowSort {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing RowSort node {}", self.info.id);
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
        let mut csv_data = CsvData::new(&file.name, file.headers.clone());

        let mut error: Option<String> = None;
        let mut sorted: Vec<Vec<String>> = file.rows.clone();
        sorted.sort_by(|a, b| {
            let row_1 = script.must_get_row_as_table(&file.headers, a);
            let row_2 = script.must_get_row_as_table(&file.headers, b);
            match script.call::<i32>(( row_1, row_2 )) {
                Ok(result) => result.cmp(&0),
                Err(e) => {
                    error = Some(format!(
                        "Error executing sort function for node {}: {}",
                        self.info.id, e
                    ));
                    std::cmp::Ordering::Equal
                }
            }
        });

        if error.is_some() {
            return Err(error.unwrap());
        }

        for row in sorted {
            csv_data.add_row(row)?;
        }

        state.add_script(&script_port, script);
        state.add_csv_data(&output_port, csv_data);
        Ok(false)
    }
}
