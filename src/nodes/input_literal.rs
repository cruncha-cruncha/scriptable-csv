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
pub struct InputLiteral {
    pub info: NodeInfo,
    pub data: InputLiteralData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct InputLiteralData {
    pub content: String,
}

// content = actual text representation of a csv, with newline characters and double quote encoding
// for example:
// "col1","col2","col3"
// "data1.1","data1.2","data1.3"
// "data2.1","data2.2","data2.3"

// TODO: validate content

// impl ValidateNode for InputLiteral {
//     fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String> {
//         for link in links {
//             let key = (
//                 link.content.data_type,
//                 link.end.port_type,
//                 link.end.port_num.as_str(),
//             );
//             match key {
//                 (ContentDataType::Control, PortType::Aggregator, "0") => {}
//                 (ContentDataType::Data, PortType::Spawn, "0") => {}
//                 _ => {
//                     return Err(format!(
//                         "InputLiteral: Invalid link {:?}",
//                         key
//                     ));
//                 }
//             }
//         }

//         Ok(())
//     }

//     fn validate_multi_shot(&self, links: &[PartialLink]) -> Result<(), String> {
//         for link in links {
//             if link.content.multi_shot {
//                 return Err(format!(
//                     "InputLiteral: Multi-shot is not supported, but found multi-shot link: {:?}",
//                     link
//                 ));
//             }
//         }
//         Ok(())
//     }
// }

// impl Runnable for InputLiteral {
//     fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
//         RunnableResult::empty()
//     }
// }
