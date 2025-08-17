use crate::flow::state::DataState;
use std::collections::HashSet;

#[derive(Debug)]
pub struct ScriptBuilder {
    instance: mlua::Lua,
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
        let last_call = format!("return {}({})", node.fn_name(), node.fn_params().join(", "));
        ScriptBuilder {
            instance: mlua::Lua::new(),
            params: node.fn_params(),
            code: vec![last_call, node.fn_code()],
            func: None,
        }
    }

    pub fn add_code(&mut self, code: &str) {
        debug_assert!(self.func.is_none(), "Function has already been compiled");
        self.code.push(code.to_string());
    }

    pub fn compile(&mut self) -> Result<(), mlua::Error> {
        debug_assert!(self.func.is_none(), "Function has already been compiled");

        self.code.reverse();
        let chunk = format!(
            "function({})\n{}\nend",
            self.params.join(", "),
            self.code.join("\n"),
        );

        log::debug!("Compiling Lua function:\n{}", chunk);

        self.func = self.instance.load(&chunk).eval().map(|f| Some(f))?;

        Ok(())
    }

    pub fn call<T: mlua::FromLuaMulti>(
        &mut self,
        args: impl mlua::IntoLuaMulti,
    ) -> Result<T, mlua::Error> {
        if self.func.is_none() {
            self.compile()?;
        }

        self.func.as_mut().unwrap().call::<T>(args)
    }

    pub fn must_get_vals_as_array(&self, values: Vec<String>) -> mlua::Table {
        let array = self
            .instance
            .create_table()
            .expect("Failed to create Lua table");
        for (i, val) in values.into_iter().enumerate() {
            array
                .set(i + 1, val)
                .expect("Failed to set value in Lua table");
        }
        array
    }

    pub fn must_get_row_as_table(&self, headers: &Vec<String>, row: &Vec<String>) -> mlua::Table {
        if headers.len() != row.len() {
            panic!(
                "Headers and row length mismatch: {} vs {}",
                headers.len(),
                row.len()
            );
        }

        let table = self
            .instance
            .create_table()
            .expect("Failed to create Lua table");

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

#[allow(dead_code)]
pub fn test_lua() {
    let instance = mlua::Lua::new();

    let func: mlua::Function = match instance
        .load(
            r#"
            function(row_1, row_2)
                return row_1["a"] + row_2["b"]
            end
    "#,
        )
        .eval()
    {
        Ok(f) => f,
        Err(e) => {
            panic!("Error loading Lua function: {}", e);
        }
    };

    let table_1 = match instance.create_table() {
        Ok(t) => t,
        Err(e) => {
            panic!("Error creating Lua table_1: {}", e);
        }
    };
    table_1.set("a", 2).unwrap();
    table_1.set("b", 3).unwrap();

    let table_2 = match instance.create_table() {
        Ok(t) => t,
        Err(e) => {
            panic!("Error creating Lua table_2: {}", e);
        }
    };
    table_2.set("a", 5).unwrap();
    table_2.set("b", 7).unwrap();

    let result = match func.call::<i32>((table_1, table_2)) {
        Ok(v) => v,
        Err(e) => {
            panic!("Error calling Lua function: {}", e);
        }
    };

    println!("Lua function result: {}", result);
}
