use std::collections::HashMap;

use crate::{
    flow::{data::Data, graph::Graph, runnable::{Runnable, RunnableResult}},
    links::port::{HasPorts, PortDescription},
    nodes::{
        column_clone::ColumnClone, column_delete::ColumnDelete, column_number::ColumnNumber,
        column_rename::ColumnRename, column_reorder::ColumnReorder,
        column_synthesize::ColumnSynthesize, input_file::InputFile, input_function::InputFunction,
        input_literal::InputLiteral, output_file::OutputFile, row_append::RowAppend,
        row_filter::RowFilter, row_merge::RowMerge, row_sort::RowSort,
        special_cross_product::SpecialCrossProduct,
    },
    setup::{config::Config, validate::ValidateNode},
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
        // self.as_info().id
        unimplemented!()
    }

    pub fn genus(&self) -> NodeGenus {
        // self.as_info().genus
        unimplemented!()
    }
}

impl HasPorts for Node {
    fn get_ports(&self) -> Vec<PortDescription> {
        unimplemented!()
    }
}

impl ValidateNode for Node {
    fn validate_multi_shot(&self, graph: &Graph) -> Result<(), Vec<String>> {
        unimplemented!()
    }

    fn validate_other(&self, graph: &Graph) -> Result<(), Vec<String>> {
        unimplemented!()
    }
}

impl Runnable for Node {
    fn exec(&self, config: &Config, input_data: &Data, graph: &Graph) -> RunnableResult {
        unimplemented!()
    }
}
