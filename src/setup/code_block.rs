use crate::{flow::{builder::FunctionBuilder, graph::Graph}, nodes::node::{HasInfo, Node}};

pub trait HasScriptFn {
    fn get_fn_name(&self) -> String;
    fn get_fn_params(&self) -> Vec<String>;
    fn get_code(&self) -> String;
}

pub trait CanCreateCodeBlock: HasInfo + HasScriptFn {}

pub fn create_code_block(
    node: &dyn CanCreateCodeBlock,
    graph: &Graph,
) -> Result<FunctionBuilder, anyhow::Error> {
    // define params
    let params = node.get_fn_params();

    // create a new FunctionBuilder
    let mut function_builder =
        FunctionBuilder::new(&params.iter().map(|s| s.as_str()).collect::<Vec<&str>>());

    // get all upstream InputFunctions, add them to the function builder
    let upstream_function_nodes = graph.get_upstream_functions(node.get_info().id);

    // order matters here, trust that the graph knows what it's doing
    for node_id in upstream_function_nodes {
        if let Some(node) = graph.get_node(node_id) {
            match node {
                Node::InputFunction(input_function) => {
                    // add the input function to the function builder
                    function_builder
                        .add_code(&input_function.data.code)
                        .expect("Failed to add input function code to FunctionBuilder");
                }
                _ => {
                    unreachable!("Expected InputFunction node, found {:?}", node);
                }
            }
        }
    }

    // add this nodes code to the FunctionBuilder
    function_builder.add_code(&node.get_code())?;

    // add 'return <fn_name>(<params>)' as the last call in the FunctionBuilder
    function_builder
        .add_code(&format!(
            "return {}({})",
            node.get_fn_name(),
            params.join(", ")
        ))
        .expect("Failed to add filter code to FunctionBuilder");

    // function builder is not compiled here, and we could technically add more code
    // but the return statement above will effectively skip it

    Ok(function_builder)
}
