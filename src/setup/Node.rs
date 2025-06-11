use crate::{
    flow::{
        data::Data,
        graph::Graph,
        runnable::{Runnable, RunnableResult},
    },
    nodes::{
        ColumnClone::ColumnClone, ColumnDelete::ColumnDelete, ColumnNumber::ColumnNumber,
        ColumnRename::ColumnRename, ColumnReorder::ColumnReorder,
        ColumnSynthesize::ColumnSynthesize, InputFile::InputFile, InputFunction::InputFunction,
        InputLiteral::InputLiteral, OutputFile::OutputFile, RowAppend::RowAppend,
        RowFilter::RowFilter, RowMerge::RowMerge, RowSort::RowSort,
        SpecialCrossProduct::SpecialCrossProduct,
    },
    setup::{validate::ValidateNode, Config::Config, Link::PartialLink},
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize, Debug, Clone)]
pub struct EmptyStruct {}

#[derive(Deserialize, Debug, Clone)]
pub struct NodeInfo {
    pub id: u32,
    pub genus: NodeGenus,
    pub colour: String,
    pub x: u32,
    pub y: u32,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum NodeGenus {
    InputFile,
    InputLiteral,
    InputFunction,
    ColumnClone,
    ColumnReorder,
    ColumnRename,
    ColumnDelete,
    ColumnSynthesize,
    ColumnNumber,
    RowSort,
    RowFilter,
    RowMerge,
    RowAppend,
    SpecialCrossProduct,
    OutputFile,
}

#[derive(Debug, Clone)]
pub enum Node {
    InputFile(InputFile),
    InputLiteral(InputLiteral),
    InputFunction(InputFunction),
    ColumnClone(ColumnClone),
    ColumnReorder(ColumnReorder),
    ColumnRename(ColumnRename),
    ColumnDelete(ColumnDelete),
    ColumnSynthesize(ColumnSynthesize),
    ColumnNumber(ColumnNumber),
    RowSort(RowSort),
    RowFilter(RowFilter),
    RowMerge(RowMerge),
    RowAppend(RowAppend),
    SpecialCrossProduct(SpecialCrossProduct),
    OutputFile(OutputFile),
}

impl Node {
    fn as_info(&self) -> &NodeInfo {
        match self {
            Node::InputFile(node) => &node.info,
            Node::InputLiteral(node) => &node.info,
            Node::InputFunction(node) => &node.info,
            Node::ColumnClone(node) => &node.info,
            Node::ColumnReorder(node) => &node.info,
            Node::ColumnRename(node) => &node.info,
            Node::ColumnDelete(node) => &node.info,
            Node::ColumnSynthesize(node) => &node.info,
            Node::ColumnNumber(node) => &node.info,
            Node::RowSort(node) => &node.info,
            Node::RowFilter(node) => &node.info,
            Node::RowMerge(node) => &node.info,
            Node::RowAppend(node) => &node.info,
            Node::SpecialCrossProduct(node) => &node.info,
            Node::OutputFile(node) => &node.info,
        }
    }

    fn as_validate(&self) -> &dyn ValidateNode {
        match self {
            Node::InputFile(node) => node,
            Node::InputLiteral(node) => node,
            Node::InputFunction(node) => node,
            Node::ColumnClone(node) => node,
            Node::ColumnReorder(node) => node,
            Node::ColumnRename(node) => node,
            Node::ColumnDelete(node) => node,
            Node::ColumnSynthesize(node) => node,
            Node::ColumnNumber(node) => node,
            Node::RowSort(node) => node,
            Node::RowFilter(node) => node,
            Node::RowMerge(node) => node,
            Node::RowAppend(node) => node,
            Node::SpecialCrossProduct(node) => node,
            Node::OutputFile(node) => node,
        }
    }

    pub fn id(&self) -> u32 {
        self.as_info().id
    }

    pub fn genus(&self) -> NodeGenus {
        self.as_info().genus
    }

    pub fn new(value: &Value) -> Result<Self, String> {
        let info = value.get("info").ok_or("Node info key is missing")?;
        let genus = info.get("genus").ok_or("Node info genus key is missing")?;
        let genus: NodeGenus = serde_json::from_value(genus.clone()).map_err(|e| e.to_string())?;

        match genus {
            NodeGenus::InputFile => {
                let node: InputFile =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::InputFile(node))
            }
            NodeGenus::InputLiteral => {
                let node: InputLiteral =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::InputLiteral(node))
            }
            NodeGenus::InputFunction => {
                let node: InputFunction =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::InputFunction(node))
            }
            NodeGenus::ColumnClone => {
                let node: ColumnClone =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::ColumnClone(node))
            }
            NodeGenus::ColumnReorder => {
                let node: ColumnReorder =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::ColumnReorder(node))
            }
            NodeGenus::ColumnRename => {
                let node: ColumnRename =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::ColumnRename(node))
            }
            NodeGenus::ColumnDelete => {
                let node: ColumnDelete =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::ColumnDelete(node))
            }
            NodeGenus::ColumnSynthesize => {
                let node: ColumnSynthesize =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::ColumnSynthesize(node))
            }
            NodeGenus::ColumnNumber => {
                let node: ColumnNumber =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::ColumnNumber(node))
            }
            NodeGenus::RowSort => {
                let node: RowSort =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::RowSort(node))
            }
            NodeGenus::RowFilter => {
                let node: RowFilter =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::RowFilter(node))
            }
            NodeGenus::RowMerge => {
                let node: RowMerge =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::RowMerge(node))
            }
            NodeGenus::RowAppend => {
                let node: RowAppend =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::RowAppend(node))
            }
            NodeGenus::SpecialCrossProduct => {
                let node: SpecialCrossProduct =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::SpecialCrossProduct(node))
            }
            NodeGenus::OutputFile => {
                let node: OutputFile =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                Ok(Node::OutputFile(node))
            }
        }
    }
}

impl ValidateNode for Node {
    fn validate_ports(&self, links: &[PartialLink]) -> Result<(), String> {
        self.as_validate().validate_ports(links)
    }

    fn validate_multi_shot(&self, links: &[PartialLink]) -> Result<(), String> {
        self.as_validate().validate_multi_shot(links)
    }
}

impl Runnable for Node {
    fn exec(&self, config: &Config, input_data: &mut Data, graph: &Graph) -> RunnableResult {
        match self {
            Node::InputFile(node) => node.exec(config, input_data, graph),
            Node::InputLiteral(node) => node.exec(config, input_data, graph),
            Node::InputFunction(node) => node.exec(config, input_data, graph),
            Node::ColumnClone(node) => node.exec(config, input_data, graph),
            Node::ColumnReorder(node) => node.exec(config, input_data, graph),
            Node::ColumnRename(node) => node.exec(config, input_data, graph),
            Node::ColumnDelete(node) => node.exec(config, input_data, graph),
            Node::ColumnSynthesize(node) => node.exec(config, input_data, graph),
            Node::ColumnNumber(node) => node.exec(config, input_data, graph),
            Node::RowSort(node) => node.exec(config, input_data, graph),
            Node::RowFilter(node) => node.exec(config, input_data, graph),
            Node::RowMerge(node) => node.exec(config, input_data, graph),
            Node::RowAppend(node) => node.exec(config, input_data, graph),
            Node::SpecialCrossProduct(node) => node.exec(config, input_data, graph),
            Node::OutputFile(node) => node.exec(config, input_data, graph),
        }
    }
}

impl EmptyStruct {
    pub fn new() -> Self {
        EmptyStruct {}
    }
}
