use std::collections::HashSet;

pub struct FunctionBuilder {
    instance: mlua::Lua,
    params: Vec<String>,
    code: Vec<String>,
    func: Option<mlua::Function>,
}

impl FunctionBuilder {
    pub fn new(params: &[&str]) -> Self {
        for param in params {
            if param.is_empty() || !param.chars().all(|c| c.is_alphanumeric() || c == '_') {
                panic!("Invalid parameter name: {}", param);
            }
        }

        FunctionBuilder {
            instance: mlua::Lua::new(),
            params: params.iter().map(|s| s.to_string()).collect(),
            code: Vec::new(),
            func: None,
        }
    }

    pub fn create_table(&self) -> mlua::Table {
        self.instance
            .create_table()
            .expect("Failed to create Lua table")
    }

    pub fn add_code(&mut self, code: &str) -> Result<(), String> {
        if self.func.is_some() {
            return Err(String::from(
                "Cannot add code after function has already been compiled",
            ));
        }
        self.code.push(code.to_string());
        Ok(())
    }

    pub fn call<T: mlua::FromLuaMulti>(
        &mut self,
        args: impl mlua::IntoLuaMulti,
    ) -> Result<T, String> {
        if self.func.is_none() {
            let chunk = format!(
                "function({})\n{}\nend",
                self.params.join(", "),
                self.code.join("\n"),
            );
            self.func = match self.instance.load(&chunk).eval() {
                Ok(func) => Some(func),
                Err(e) => return Err(e.to_string()),
            };
        }

        self.func
            .as_mut()
            .unwrap()
            .call::<T>(args)
            .map_err(|e| e.to_string())
    }

    pub fn row_to_arg(&self, headers: &csv::StringRecord, row: &csv::StringRecord) -> mlua::Value {
        if headers.len() != row.len() {
            panic!(
                "Headers and row length mismatch: {} vs {}",
                headers.len(),
                row.len()
            );
        }
        let table = self.create_table();
        let mut already_seen: HashSet<String> = HashSet::new();
        for (i, value) in row.iter().enumerate() {
            let header = headers.get(i).expect("Header index out of bounds");
            if already_seen.contains(header) {
                continue;
            } else {
                already_seen.insert(header.to_string());
            }
            table
                .set(header, value)
                .expect("Failed to set value in Lua table");
        }
        mlua::Value::Table(table)
    }
}
