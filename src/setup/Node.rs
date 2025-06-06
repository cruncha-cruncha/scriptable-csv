use crate::{
    nodes::{
        ColumnClone::ColumnClone, ColumnDelete::ColumnDelete, ColumnNumber::ColumnNumber,
        ColumnRename::ColumnRename, ColumnReorder::ColumnReorder,
        ColumnSynthesize::ColumnSynthesize, InputFile::InputFile, InputFunction::InputFunction,
        InputLiteral::InputLiteral, OutputFile::OutputFile, RowAppend::RowAppend,
        RowFilter::RowFilter, RowMerge::RowMerge, RowSort::RowSort,
        SpecialCrossProduct::SpecialCrossProduct,
    },
    setup::{validate::ValidateNode, Link::PartialLink},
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
    pub fn id(&self) -> u32 {
        match self {
            Node::InputFile(node) => node.info.id,
            Node::InputLiteral(node) => node.info.id,
            Node::InputFunction(node) => node.info.id,
            Node::ColumnClone(node) => node.info.id,
            Node::ColumnReorder(node) => node.info.id,
            Node::ColumnRename(node) => node.info.id,
            Node::ColumnDelete(node) => node.info.id,
            Node::ColumnSynthesize(node) => node.info.id,
            Node::ColumnNumber(node) => node.info.id,
            Node::RowSort(node) => node.info.id,
            Node::RowFilter(node) => node.info.id,
            Node::RowMerge(node) => node.info.id,
            Node::RowAppend(node) => node.info.id,
            Node::SpecialCrossProduct(node) => node.info.id,
            Node::OutputFile(node) => node.info.id,
        }
    }

    pub fn genus(&self) -> NodeGenus {
        match self {
            Node::InputFile(_) => NodeGenus::InputFile,
            Node::InputLiteral(_) => NodeGenus::InputLiteral,
            Node::InputFunction(_) => NodeGenus::InputFunction,
            Node::ColumnClone(_) => NodeGenus::ColumnClone,
            Node::ColumnReorder(_) => NodeGenus::ColumnReorder,
            Node::ColumnRename(_) => NodeGenus::ColumnRename,
            Node::ColumnDelete(_) => NodeGenus::ColumnDelete,
            Node::ColumnSynthesize(_) => NodeGenus::ColumnSynthesize,
            Node::ColumnNumber(_) => NodeGenus::ColumnNumber,
            Node::RowSort(_) => NodeGenus::RowSort,
            Node::RowFilter(_) => NodeGenus::RowFilter,
            Node::RowMerge(_) => NodeGenus::RowMerge,
            Node::RowAppend(_) => NodeGenus::RowAppend,
            Node::SpecialCrossProduct(_) => NodeGenus::SpecialCrossProduct,
            Node::OutputFile(_) => NodeGenus::OutputFile,
        }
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
        match self {
            Node::InputFile(node) => node.validate_ports(links),
            Node::InputLiteral(node) => node.validate_ports(links),
            Node::InputFunction(node) => node.validate_ports(links),
            Node::ColumnClone(node) => node.validate_ports(links),
            Node::ColumnReorder(node) => node.validate_ports(links),
            Node::ColumnRename(node) => node.validate_ports(links),
            Node::ColumnDelete(node) => node.validate_ports(links),
            Node::ColumnSynthesize(node) => node.validate_ports(links),
            Node::ColumnNumber(node) => node.validate_ports(links),
            Node::RowSort(node) => node.validate_ports(links),
            Node::RowFilter(node) => node.validate_ports(links),
            Node::RowMerge(node) => node.validate_ports(links),
            Node::RowAppend(node) => node.validate_ports(links),
            Node::SpecialCrossProduct(node) => node.validate_ports(links),
            Node::OutputFile(node) => node.validate_ports(links),
        }
    }

    fn validate_multi_shot(&self, links: &[PartialLink]) -> Result<(), String> {
        match self {
            Node::InputFile(node) => node.validate_multi_shot(links),
            Node::InputLiteral(node) => node.validate_multi_shot(links),
            Node::InputFunction(node) => node.validate_multi_shot(links),
            Node::ColumnClone(node) => node.validate_multi_shot(links),
            Node::ColumnReorder(node) => node.validate_multi_shot(links),
            Node::ColumnRename(node) => node.validate_multi_shot(links),
            Node::ColumnDelete(node) => node.validate_multi_shot(links),
            Node::ColumnSynthesize(node) => node.validate_multi_shot(links),
            Node::ColumnNumber(node) => node.validate_multi_shot(links),
            Node::RowSort(node) => node.validate_multi_shot(links),
            Node::RowFilter(node) => node.validate_multi_shot(links),
            Node::RowMerge(node) => node.validate_multi_shot(links),
            Node::RowAppend(node) => node.validate_multi_shot(links),
            Node::SpecialCrossProduct(node) => node.validate_multi_shot(links),
            Node::OutputFile(node) => node.validate_multi_shot(links),
        }
    }
}

impl EmptyStruct {
    pub fn new() -> Self {
        EmptyStruct {}
    }
}
