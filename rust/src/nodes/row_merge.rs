use std::collections::HashMap;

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
    setup::validate::{ValidateNode, ValidationErr},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct RowMerge {
    pub info: NodeInfo,
    pub data: RowMergeData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RowMergeData {
    pub code: String,
}

// a special function (header, vals) => { return something;}
// where header is a column header, and vals is an array of all values in that column (grouped by a unique set of columns)
// so this function will get called at least once per header (aka column, aka name) that is not in terminus 1

impl HasInfo for RowMerge {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl CanBuildScript for RowMerge {
    fn fn_name(&self) -> String {
        "merge".to_string()
    }
    fn fn_params(&self) -> Vec<String> {
        vec!["header".to_string(), "vals".to_string()]
    }
    fn fn_code(&self) -> String {
        self.data.code.clone()
    }
}

impl HasPorts for RowMerge {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![
            PortDescription::new(self.info.id, 0, PortType::Terminus, ContentDataType::Data),
            PortDescription::new(self.info.id, 1, PortType::OneShot, ContentDataType::Data),
            PortDescription::new(self.info.id, 2, PortType::Aggregator, ContentDataType::Code),
            PortDescription::new(self.info.id, 3, PortType::Spawn, ContentDataType::Data),
        ]
    }
}

impl ValidateNode for RowMerge {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        LinkHelpers::max_one_multi_shot_data_input(self, graph)?;
        LinkHelpers::multi_out_iff_in(self, graph)?;
        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // the code will either work or it won't lol
        Ok(())
    }
}

impl NodeTrait for RowMerge {}

impl Executable for RowMerge {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing RowMerge node {}", self.info.id);
        let input_port = self.must_get_link_port(0);
        let unique_port = self.must_get_link_port(1);
        let script_port = self.must_get_link_port(2);
        let output_port = self.must_get_link_port(3);

        let input_file = state.get_next_csv_data(&input_port);
        let unique_file = state.get_next_csv_data(&unique_port);
        let all_closed =
            state.all_queues_closed(&input_port) && state.all_queues_closed(&unique_port);
        if input_file.is_none() && all_closed {
            state.close_queue(&output_port);
            return Ok(true);
        } else if input_file.is_some() && unique_file.is_none() {
            state.unread_csv_data(&input_port);
            return Ok(false);
        } else if input_file.is_none() && unique_file.is_some() {
            state.unread_csv_data(&unique_port);
            return Ok(false);
        } else if input_file.is_none() && unique_file.is_none() {
            return Ok(false);
        }

        // input_file is some and unique_file is some, ready to proceed
        let input_file = input_file.unwrap();
        let unique_file = unique_file.unwrap();
        
        let bit_mask: Vec<bool> = input_file
            .headers
            .iter()
            .map(|h| unique_file.headers.contains(h))
            .collect();
        for header in unique_file.headers.iter() {
            if !input_file.headers.contains(header) {
                return Err(format!(
                    "Unique header '{}' not found in input file headers: {:?}",
                    header, input_file.headers
                ));
            }
        }

        let mut unique_data: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, row) in input_file.rows.iter().enumerate() {
            let key = UniqueData::masked_key(&bit_mask, &row);
            unique_data.entry(key).or_insert_with(|| vec![]).push(i);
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

        let mut csv_data = CsvData::new(&input_file.name, input_file.headers.clone());

        let mut unique_data = unique_data.values().collect::<Vec<_>>();
        unique_data.sort_by_key(|v| v[0]);
        for indices in unique_data.iter() {
            let indices = *indices;
            let mut sample_row = input_file.rows[indices[0]].clone();

            for (i, mask) in bit_mask.iter().enumerate() {
                if *mask {
                    continue;
                }

                let mut values: Vec<String> = Vec::new();
                for row_index in indices {
                    values.push(input_file.must_get_value(i, *row_index).clone());
                }

                let header = input_file.must_get_header(i);
                let header = script.as_str(header);
                let array = script.as_list(values);
                let result = script
                    .call::<String>(vec![header, array])
                    .map_err(|e| e.to_string())?;
                sample_row[i] = result;
            }

            csv_data.add_row(sample_row)?;
        }

        state.add_script(&script_port, script);
        state.add_csv_data(&output_port, csv_data);
        Ok(false)
    }
}

// UniqueData was originally used to store information, but now is just used to implement functions
// it is the intermediate step between input and output
// Example of how unique data is calculated:
// define data_csv csv as [["first","second","third"],["A","B","C"],["A","1","1"],["A","2","C"],["B","B","A"]]
// (so the headers are "first", "second", and "third")
// and define unique_csv as ["first","third"] (or ["third","first"], because order doesn't matter in unique_csv)
// -> then bit_mask would be [true, false, true], because "first" and "third" are present in both data_csv and unique_csv
// -> bit_mask.len() is always the same as data_csv.headers.len()
// -> bit_mask[x] is true iff data_csv.headers[x] is in unique_csv
// and now let's iterate through the rows:
// ["A","B","C"] has key "|A|C|", so a new entry in unique_data is created with row_numbers = [0]
// ["A","1","1"] has key "|A|1|", so a new entry in unique_data is created with row_numbers = [1]
// ["A","2","C"] has key "|A|C|", which already exists in unique_data, so the entry is updated to row_numbers = [0,2]
// ["B","B","A"] has key "|B|A|", so a new entry in unique_data is created with row_numbers = [3]
// at the end, we have a structure like
// "|A|C|": [0,2],
// "|A|1|": [1],
// "|B|A|": [3]

struct UniqueData {}

impl UniqueData {
    fn masked_key(mask: &[bool], row: &[String]) -> String {
        let mut out = String::from("|");
        for (bit, value) in mask.iter().zip(row.iter()) {
            if *bit {
                out.push_str(&format!("{}|", value));
            }
        }
        out
    }
}
