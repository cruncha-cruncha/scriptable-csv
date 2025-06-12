use crate::{
    flow::{
        data::Data,
        graph::Graph,
        runnable::{Runnable, RunnableResult},
    },
    nodes::node::NodeInfo,
    setup::{config::Config, validate::ValidateNode},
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

// terminus 0 is the eventual output csv
// terminus 1 specifies unique columns: if none provided, no columns are unique, so there will be at most one output row
// body is the special function (f, r, m) => { ... }
// unlike other functions, return does nothing.
// unlike other functions, r is an object and must use r["column"] notation. It represents the output row.
// cannot have a known column in both r[] AND terminus 1, or at least that doesn't make sense; it's 'merge' value will be effectively discarded.
// m is a function, and can be used to access an array of other rows. You are not limited to r["col_x"] = m("col_x")...; is perfectly legal to do r["col_x"] = m("col_y")...
// m("unique_col") is legal, but will be an array of only one element
// if error_level is "fail" then, cannot have an unknown column in r[], m(), or unique column terminus. Otherwise, unknowns will simply be discarded.
// AN EXAMPLE: summing values in the "point" column might look like: r["point"] = m("point").reduce((a, b) => a + b);

// OR
// could be a special function (name, vals) => { return something;}
// where name is the name of a column, and vals is an array of all values in that column (grouped by a unique set of columns)

// impl ValidateNode for RowMerge {
//     fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String> {
//         for link in links {
//             let key = (
//                 link.content.data_type,
//                 link.end.port_type,
//                 link.end.port_num.as_str(),
//             );
//             match key {
//                 (ContentDataType::Data, PortType::Terminus, "0") => {}
//                 (ContentDataType::Data, PortType::Terminus, "1") => {} // unique columns
//                 (ContentDataType::Control, PortType::Aggregator, "0") => {}
//                 (ContentDataType::Data, PortType::Spawn, "0") => {}
//                 _ => {
//                     return Err(format!(
//                         "RowMerge: Invalid link {:?}",
//                         key
//                     ));
//                 }
//             }
//         }

//         Ok(())
//     }

//     fn validate_multi_shot(&self, links: &[PartialLink]) -> Result<(), String> {
//         let mut multi_shot = false;
//         if links.iter().any(|link| {
//             link.content.multi_shot
//                 && link.content.data_type == ContentDataType::Data
//                 && link.end.port_type == PortType::Terminus
//         }) {
//             multi_shot = true;
//         }

//         for link in links {
//             if link.content.data_type == ContentDataType::Data
//                 && link.end.port_type == PortType::Spawn
//                 && link.content.multi_shot != multi_shot
//             {
//                 return Err(format!(
//                     "RowMerge: Spawn port must match multi_shot status of terminus port, but found mismatch: {:?}",
//                     link
//                 ));
//             }
//         }

//         Ok(())
//     }
// }

// impl Runnable for RowMerge {
//     fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
//         RunnableResult::empty()
//     }
// }
