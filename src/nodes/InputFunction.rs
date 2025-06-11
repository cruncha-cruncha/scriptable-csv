use crate::{
    flow::{data::Data, graph::Graph, runnable::{Runnable, RunnableResult}}, setup::{
        validate::ValidateNode, Config::Config, Link::{ContentDataType, PartialLink, PortType}, Node::NodeInfo
    }
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct InputFunction {
    pub info: NodeInfo,
    data: InputFunctionData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct InputFunctionData {
    pub exposed: String,
    pub code: String,
}

// exposes = when this flow is exported, anything with an 'exposed' value will show up as a field in the node
// code = any code; anything at all

impl InputFunction {
    pub fn code(&self) -> String {
        self.data.code.clone()
    }

    pub fn exposed(&self) -> String {
        self.data.exposed.clone()
    }
}

impl ValidateNode for InputFunction {
    fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String> {
        for link in links {
            let key = (
                link.content.data_type,
                link.end.port_type,
                link.end.port_num.as_str(),
            );
            match key {
                (ContentDataType::Control, PortType::Aggregator, "0") => {}
                (ContentDataType::Control, PortType::Spawn, "0") => {}
                _ => {
                    return Err(format!(
                        "InputFunction: Invalid link {:?}",
                        key
                    ));
                }
            }
        }

        Ok(())
    }

    fn validate_multi_shot(&self, links: &[PartialLink]) -> Result<(), String> {
        for link in links {
            if link.content.multi_shot {
                return Err(format!(
                    "InputFunction: Multi-shot is not supported, but found multi-shot link: {:?}",
                    link
                ));
            }
        }

        Ok(())
    }
}

impl Runnable for InputFunction {
    fn exec(&self, config: &Config, input_data: &mut Data, graph: &Graph) -> RunnableResult {
        RunnableResult::with_error("InputFunction does not implement exec")
    }
}
