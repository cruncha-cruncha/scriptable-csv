use crate::{flow::{ data::Graph, plan::ContextBuilder}, setup::Config::Config};

trait Execute {
    fn exec(&self, config: &Config, builder: &mut ContextBuilder, graph: &Graph) -> Result<(), String>;
}