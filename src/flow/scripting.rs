use std::collections::HashSet;

use log::debug;

use crate::flow::state::DataState;

pub struct ScriptBuilder {
    instance: mlua::Lua,
    name: String,
    params: Vec<String>,
    code: Vec<String>,
    func: Option<mlua::Function>,
}

pub trait CanBuildScript {
    fn fn_name(&self) -> String;
    fn fn_params(&self) -> Vec<String>;
    fn fn_code(&self) -> String;
}

impl ScriptBuilder {
    pub fn new(node: &dyn CanBuildScript) -> Self {
        let last_call = format!("{}({})", node.fn_name(), node.fn_params().join(", "));
        ScriptBuilder {
            instance: mlua::Lua::new(),
            name: node.fn_name(),
            params: node.fn_params(),
            code: vec![last_call, node.fn_code()],
            func: None,
        }
    }

    pub fn add_code(&mut self, code: &str) {
        if self.func.is_some() {
            panic!("Cannot add code after function has already been compiled");
        }
        self.code.push(code.to_string());
    }

    pub fn compile(&mut self) -> Result<(), mlua::Error> {
        if self.func.is_some() {
            panic!("Function has already been compiled");
        }

        self.code.reverse();
        let chunk = format!(
            "function({})\n{}\nend",
            self.params.join(", "),
            self.code.join("\n"),
        );

        debug!("Compiling Lua function:\n{}", chunk);

        self.func = self
            .instance
            .load(&chunk)
            .eval()
            .map(|f| Some(f))?;

        Ok(())
    }

    pub fn call<T: mlua::FromLuaMulti>(
        &mut self,
        args: impl mlua::IntoLuaMulti,
    ) -> Result<T, mlua::Error> {
        if self.func.is_none() {
            self.compile()?;
        }

        self.func
            .as_mut()
            .unwrap()
            .call::<T>(args)
    }

    pub fn row_as_table(&self, headers: &Vec<String>, row: &Vec<String>) -> mlua::Table {
        if headers.len() != row.len() {
            panic!(
                "Headers and row length mismatch: {} vs {}",
                headers.len(),
                row.len()
            );
        }

        let table = self.instance.create_table().expect("Failed to create Lua table");

        let mut fresh: HashSet<&String> = HashSet::new();
        for (col, val) in headers.iter().zip(row.iter()) {
            if !fresh.insert(col) {
                continue;
            }
            table
                .set(col.to_owned(), val.to_owned())
                .expect("Failed to set value in Lua table");
        }

        table
    }

    pub fn add_all_upstream_code(&mut self, node_id: u32, state: &DataState) {
        let upstream_code = state.get_all_func_code(node_id);
        for code in upstream_code {
            self.add_code(code);
        }
    }
}
