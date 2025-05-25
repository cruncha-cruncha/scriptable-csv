use crate::nodes::{
    ColumnClone::ColumnClone, ColumnDelete::ColumnDelete, ColumnNumber::ColumnNumber,
    ColumnRename::ColumnRename, ColumnReorder::ColumnReorder, ColumnSynthesize::ColumnSynthesize,
    InputControl::InputControl, InputFile::InputFile, InputFunction::InputFunction,
    InputLiteral::InputLiteral, OutputFile::OutputFile, RowAppend::RowAppend, RowFilter::RowFilter,
    RowMerge::RowMerge, RowSort::RowSort, SpecialCrossProduct::SpecialCrossProduct,
    SpecialPivot::SpecialPivot, SpecialRotate::SpecialRotate,
};

use super::{validate::ValidateNode, Link::PartialLink};
use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct Node {
    pub info: NodeInfo,
    pub data: NodeData,
}

#[derive(Deserialize, Debug, Clone)]
pub struct NodeInfo {
    pub id: u32,
    pub genus: NodeGenus,
    pub x: u32,
    pub y: u32,
}

impl Node {
    pub fn id(&self) -> u32 {
        self.info.id
    }

    pub fn genus(&self) -> NodeGenus {
        self.data.genus()
    }
}

impl ValidateNode for Node {
    fn validate_ports(&self, links: &[PartialLink]) -> bool {
        self.data.validate_ports(links)
    }

    fn validate_multi_shot(&self, links: &[PartialLink]) -> bool {
        self.data.validate_multi_shot(links)
    }

    fn validate_data(&self) -> bool {
        self.data.validate_data()
    }
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum NodeGenus {
    InputFile,
    InputLiteral,
    InputFunction,
    InputControl,
    ColumnClone,
    ColumnReorder, // how is this going to work?
    ColumnRename,
    ColumnDelete,
    ColumnSynthesize,
    ColumnNumber,
    RowSort,
    RowFilter,
    RowMerge,
    RowAppend,
    SpecialCrossProduct,
    SpecialRotate,
    SpecialPivot,
    OutputFile,
}

#[derive(Debug, Clone)]
pub enum NodeData {
    InputFile(InputFile),
    InputLiteral(InputLiteral),
    InputFunction(InputFunction),
    InputControl(InputControl),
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
    SpecialRotate(SpecialRotate),
    SpecialPivot(SpecialPivot),
    OutputFile(OutputFile),
}

impl NodeData {
    fn as_validate(&self) -> Box<&dyn ValidateNode> {
        match self {
            NodeData::InputFile(d) => Box::new(d),
            NodeData::InputLiteral(d) => Box::new(d),
            NodeData::InputFunction(d) => Box::new(d),
            NodeData::InputControl(d) => Box::new(d),
            NodeData::ColumnClone(d) => Box::new(d),
            NodeData::ColumnReorder(d) => Box::new(d),
            NodeData::ColumnRename(d) => Box::new(d),
            NodeData::ColumnDelete(d) => Box::new(d),
            NodeData::ColumnSynthesize(d) => Box::new(d),
            NodeData::ColumnNumber(d) => Box::new(d),
            NodeData::RowSort(d) => Box::new(d),
            NodeData::RowFilter(d) => Box::new(d),
            NodeData::RowMerge(d) => Box::new(d),
            NodeData::RowAppend(d) => Box::new(d),
            NodeData::SpecialCrossProduct(d) => Box::new(d),
            NodeData::SpecialRotate(d) => Box::new(d),
            NodeData::SpecialPivot(d) => Box::new(d),
            NodeData::OutputFile(d) => Box::new(d),
        }
    }
}

impl ValidateNode for NodeData {
    fn validate_ports(&self, links: &[PartialLink]) -> bool {
        self.as_validate().validate_ports(links)
    }

    fn validate_multi_shot(&self, links: &[PartialLink]) -> bool {
        self.as_validate().validate_multi_shot(links)
    }

    fn validate_data(&self) -> bool {
        false
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ControlGenus {
    Boolean,
    Integer,
    Float,
    Price,
    Text,
    Date,
    Time,
}

impl NodeData {
    pub fn new(genus: NodeGenus, value: Value) -> Result<Self, String> {
        match genus {
            NodeGenus::InputFile => Ok(NodeData::InputFile(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::InputLiteral => Ok(NodeData::InputLiteral(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::InputFunction => Ok(NodeData::InputFunction(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::InputControl => Ok(NodeData::InputControl(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::ColumnClone => Ok(NodeData::ColumnClone(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::ColumnReorder => Ok(NodeData::ColumnReorder(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::ColumnRename => Ok(NodeData::ColumnRename(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::ColumnDelete => Ok(NodeData::ColumnDelete(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::ColumnSynthesize => Ok(NodeData::ColumnSynthesize(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::ColumnNumber => Ok(NodeData::ColumnNumber(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::RowSort => Ok(NodeData::RowSort(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::RowFilter => Ok(NodeData::RowFilter(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::RowMerge => Ok(NodeData::RowMerge(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::RowAppend => Ok(NodeData::RowAppend(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::SpecialCrossProduct => Ok(NodeData::SpecialCrossProduct(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::SpecialRotate => Ok(NodeData::SpecialRotate(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::SpecialPivot => Ok(NodeData::SpecialPivot(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
            NodeGenus::OutputFile => Ok(NodeData::OutputFile(
                serde_json::from_value(value).map_err(|e| e.to_string())?,
            )),
        }
    }

    pub fn genus(&self) -> NodeGenus {
        match self {
            NodeData::InputFile(_) => NodeGenus::InputFile,
            NodeData::InputLiteral(_) => NodeGenus::InputLiteral,
            NodeData::InputFunction(_) => NodeGenus::InputFunction,
            NodeData::InputControl(_) => NodeGenus::InputControl,
            NodeData::ColumnClone(_) => NodeGenus::ColumnClone,
            NodeData::ColumnReorder(_) => NodeGenus::ColumnReorder,
            NodeData::ColumnRename(_) => NodeGenus::ColumnRename,
            NodeData::ColumnDelete(_) => NodeGenus::ColumnDelete,
            NodeData::ColumnSynthesize(_) => NodeGenus::ColumnSynthesize,
            NodeData::ColumnNumber(_) => NodeGenus::ColumnNumber,
            NodeData::RowSort(_) => NodeGenus::RowSort,
            NodeData::RowFilter(_) => NodeGenus::RowFilter,
            NodeData::RowMerge(_) => NodeGenus::RowMerge,
            NodeData::RowAppend(_) => NodeGenus::RowAppend,
            NodeData::SpecialCrossProduct(_) => NodeGenus::SpecialCrossProduct,
            NodeData::SpecialRotate(_) => NodeGenus::SpecialRotate,
            NodeData::SpecialPivot(_) => NodeGenus::SpecialPivot,
            NodeData::OutputFile(_) => NodeGenus::OutputFile,
        }
    }
}
