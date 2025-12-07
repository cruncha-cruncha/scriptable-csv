use std::vec;

use wasm_bindgen::prelude::*;

// first modify rustpython-vm Cargo.toml to include feature `custom = ["compiler", "wasmbind", "stdio", "getrandom/wasm_js"]`
// (these are the default flags plus getrandom/wwasm_js)
// then can build by running: RUSTFLAGS='--cfg getrandom_backend="wasm_js"' wasm-pack build --target web --features "rustpython-vm/custom"

mod flow;
mod links;
mod nodes;
mod setup;

#[wasm_bindgen]
extern "C" {
    pub fn alert(s: &str);
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[wasm_bindgen]
pub fn greet(name: &str) {
    alert(&format!("Hello, {}!", name));
}

#[wasm_bindgen]
pub fn quick_validate(
    raw_config: JsValue,
    raw_links: Vec<JsValue>,
    raw_nodes: Vec<JsValue>,
) -> Vec<JsValue> {
    let mut parse_err = String::new();
    let config: setup::config::Config = match serde_wasm_bindgen::from_value(raw_config) {
        Ok(c) => c,
        Err(e) => {
            parse_err = format!("Config parse error: {}", e);
            log(&parse_err);
            setup::config::Config::default()
        }
    };
    // log(&format!("Config received: {:?}", config));

    let links: Vec<links::link::Link> = raw_links
        .iter()
        .filter_map(|link| match serde_wasm_bindgen::from_value(link.clone()) {
            Ok(l) => Some(l),
            Err(e) => {
                parse_err = format!("Link parse error: {}", e);
                log(&parse_err);
                None
            }
        })
        .collect();
    // log(&format!("Links received: {:?}", links));

    let nodes: Vec<nodes::node::Node> = raw_nodes
        .iter()
        .filter_map(|node| match serde_wasm_bindgen::from_value(node.clone()) {
            Ok(n) => Some(n),
            Err(e) => {
                parse_err = format!("Node parse error: {}", e);
                log(&parse_err);
                None
            }
        })
        .collect();
    // log(&format!("Nodes received: {:?}", nodes));

    if !parse_err.is_empty() {
        debug_assert!(false, "One or more parse errors occurred!");
        return vec![
            serde_wasm_bindgen::to_value(&setup::validate::ValidationErr {
                message: format!("One or more parse errors occurred. This is a fatal error and should never happen in production; please contact the manufacturer. Details: {}", parse_err).to_string(),
                location: setup::validate::ValidationErrLocation::Graph { },
            })
            .unwrap(),
        ];
    }

    let links = links::utils::Links::from_vec(links);
    let nodes = nodes::utils::Nodes::from_vec(nodes);
    let graph = flow::graph::Graph::new(nodes, links);

    match setup::validate::validate(&config, &graph) {
        Ok(_) => {
            return vec![];
        }
        Err(errors) => {
            return errors
                .into_iter()
                .map(|e| serde_wasm_bindgen::to_value(&e).unwrap())
                .collect();
        }
    }
}
