use crate::{
    flow::{execution::Executable, graph::Graph, state::DataState},
    links::port::{HasPorts, PortDescription},
    nodes::{
        column_clone::ColumnClone, column_reorder::ColumnReorder, column_number::ColumnNumber,
        column_rename::ColumnRename, column_synthesize::ColumnSynthesize, input_file::InputFile,
        input_function::InputFunction, input_literal::InputLiteral,
        output_directory::OutputDirectory, row_append::RowAppend, row_filter::RowFilter,
        row_merge::RowMerge, row_sort::RowSort, special_cross_product::SpecialCrossProduct,
    },
    setup::validate::ValidateNode,
};
use serde::Deserialize;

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
    ColumnClone,
    ColumnReorder,
    ColumnNumber,
    ColumnRename,
    ColumnSynthesize,
    InputFile,
    InputFunction,
    InputLiteral,
    OutputDirectory,
    RowAppend,
    RowFilter,
    RowMerge,
    RowSort,
    SpecialCrossProduct,
}

#[derive(Debug, Clone)]
pub enum Node {
    ColumnClone(ColumnClone),
    ColumnReorder(ColumnReorder),
    ColumnNumber(ColumnNumber),
    ColumnRename(ColumnRename),
    ColumnSynthesize(ColumnSynthesize),
    InputFile(InputFile),
    InputFunction(InputFunction),
    InputLiteral(InputLiteral),
    OutputDirectory(OutputDirectory),
    RowAppend(RowAppend),
    RowFilter(RowFilter),
    RowMerge(RowMerge),
    RowSort(RowSort),
    SpecialCrossProduct(SpecialCrossProduct),
}

impl Node {
    pub fn id(&self) -> u32 {
        self.as_trait().get_info().id
    }

    pub fn genus(&self) -> NodeGenus {
        self.as_trait().get_info().genus
    }

    pub fn as_trait(&self) -> &dyn NodeTrait {
        match self {
            Node::ColumnClone(node) => node,
            Node::ColumnReorder(node) => node,
            Node::ColumnNumber(node) => node,
            Node::ColumnRename(node) => node,
            Node::ColumnSynthesize(node) => node,
            Node::InputFile(node) => node,
            Node::InputFunction(node) => node,
            Node::InputLiteral(node) => node,
            Node::OutputDirectory(node) => node,
            Node::RowAppend(node) => node,
            Node::RowFilter(node) => node,
            Node::RowMerge(node) => node,
            Node::RowSort(node) => node,
            Node::SpecialCrossProduct(node) => node,
        }
    }
}

pub trait HasInfo {
    fn get_info(&self) -> &NodeInfo;
}

impl HasInfo for Node {
    fn get_info(&self) -> &NodeInfo {
        self.as_trait().get_info()
    }
}

impl HasPorts for Node {
    fn get_ports(&self) -> Vec<PortDescription> {
        self.as_trait().get_ports()
    }
}

impl ValidateNode for Node {
    fn validate_link_logic(&self, graph: &Graph) -> Result<(), String> {
        self.as_trait().validate_link_logic(graph)
    }

    fn validate_other(&self, graph: &Graph) -> Result<(), String> {
        self.as_trait().validate_other(graph)
    }
}

impl Executable for Node {
    // TODO: this is just a placeholder while we implement the nodes
    fn exec(&self, state: &mut DataState) -> Result<bool, String> {
        match self {
            Node::InputFile(n) => n.exec(state),
            Node::InputLiteral(n) => n.exec(state),
            Node::OutputDirectory(n) => n.exec(state),
            Node::RowFilter(n) => n.exec(state),
            Node::InputFunction(n) => n.exec(state),
            Node::ColumnRename(n) => n.exec(state),
            Node::ColumnClone(n) => n.exec(state),
            Node::ColumnReorder(n) => n.exec(state),
            Node::ColumnNumber(n) => n.exec(state),
            Node::ColumnSynthesize(n) => n.exec(state),
            Node::RowAppend(n) => n.exec(state),
            Node::RowSort(n) => n.exec(state),
            Node::RowMerge(n) => n.exec(state),
            Node::SpecialCrossProduct(n) => n.exec(state),
            _ => Err(format!("Node type not implemented: {:?}", self)),
        }
    }
}

pub trait NodeTrait: HasInfo + HasPorts + ValidateNode {}

impl NodeTrait for Node {}
