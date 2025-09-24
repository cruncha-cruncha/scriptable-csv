use wasm_bindgen::prelude::*;

// first modify rustpython-vm Cargo.toml to include feature `custom = ["compiler", "wasmbind", "stdio", "getrandom/wasm_js"]`
// (these are the default flags plus getrandom/wwasm_js)
// then can build by running: RUSTFLAGS='--cfg getrandom_backend="wasm_js"' wasm-pack build --target web --features "rustpython-vm/custom"

#[wasm_bindgen]
extern "C" {
    pub fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet(name: &str) {
    alert(&format!("Hello, {}!", name));
}