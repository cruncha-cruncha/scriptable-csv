use crate::{
    flow::{csv_data::CsvData, execution::Executable, graph::Graph, state::DataState},
    links::{
        link::ContentDataType,
        port::{HasPorts, PortDescription, PortType},
    },
    nodes::node::{HasInfo, NodeInfo, NodeTrait},
    setup::validate::{ValidateNode, ValidationErr, ValidationErrLocation},
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct InputLiteral {
    pub info: NodeInfo,
    pub data: InputLiteralData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct InputLiteralData {
    pub name: String,
    pub exposed: bool,
    pub content: String,
}

// name = name of the file
// exposed = whether or not this will be exposed as a port when this flow is exported
// content = actual text representation of a csv, with newline characters and double quote encoding
// for example: "col1","col2","col3"\n"data1.1","data1.2","data1.3"\n"data2.1","data2.2","data2.3"

impl HasInfo for InputLiteral {
    fn get_info(&self) -> &NodeInfo {
        &self.info
    }
}

impl HasPorts for InputLiteral {
    fn get_ports(&self) -> Vec<PortDescription> {
        vec![PortDescription::new(
            self.info.id,
            0,
            PortType::Spawn,
            ContentDataType::Data,
        )]
    }
}

impl ValidateNode for InputLiteral {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), ValidationErr> {
        let spawn_links = graph.links_by_port(&self.must_get_link_port(0));

        // is not multi-shot
        for link in spawn_links {
            if link.content.multi_shot {
                return Err(ValidationErr {
                    message: format!(
                    "Node {} ({:?}) has multi-shot data output, but only single-shot is supported.",
                    self.info.id, self.info.genus,
                ),
                    location: ValidationErrLocation::Node {
                        node: true,
                        node_id: self.info.id,
                    },
                });
            }
        }

        Ok(())
    }

    fn validate_other(&self, _graph: &Graph) -> Result<(), ValidationErr> {
        // leave the validation for runtime
        Ok(())
    }
}

impl NodeTrait for InputLiteral {}

impl Executable for InputLiteral {
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        log::debug!("Executing InputLiteral node {}", self.info.id);
        let data = CsvData::read_from_str(&self.data.name, &self.data.content)
            .map_err(|e| format!("Error reading CSV data: {}", e))?;
        let output_port = self.must_get_link_port(0);
        state.add_csv_data(&output_port, data);
        state.close_queue(&output_port);
        Ok(true)
    }
}
