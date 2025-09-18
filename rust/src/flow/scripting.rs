use crate::flow::state::DataState;

pub trait CanBuildScript {
    fn fn_name(&self) -> String;
    fn fn_params(&self) -> Vec<String>;
    fn fn_code(&self) -> String;
}

pub struct ScriptBuilder {
    interpreter: rustpython_vm::Interpreter,
    func_name: String,
    // params: Vec<String>,
    code: Vec<String>,
    obj: Option<rustpython_vm::PyObjectRef>,
}

impl ScriptBuilder {
    pub fn new(node: &dyn CanBuildScript) -> Self {
        ScriptBuilder {
            interpreter: rustpython_vm::Interpreter::without_stdlib(Default::default()),
            func_name: node.fn_name(),
            code: vec![node.fn_code()],
            obj: None,
        }
    }

    pub fn new_no_code(fn_name: &str) -> Self {
        ScriptBuilder {
            // this does not include regex (import re) and other stdlib packages
            interpreter: rustpython_vm::Interpreter::without_stdlib(Default::default()),
            func_name: fn_name.to_string(),
            code: vec![],
            obj: None,
        }
    }

    pub fn add_code(&mut self, code: &str) {
        debug_assert!(self.obj.is_none(), "Function has already been compiled");
        self.code.push(code.to_string());
    }

    pub fn compile(&mut self) -> Result<(), String> {
        debug_assert!(self.obj.is_none(), "Function has already been compiled");

        self.code.reverse();
        let chunk = self.code.join("\n");

        log::debug!("Compiling Python function:\n{}\n{:?}", chunk, self.code);

        let mut error: Option<String> = None;
        self.interpreter.enter(|vm| {
            let code_obj = match vm.compile(
                &chunk,
                rustpython_vm::compiler::Mode::Exec,
                "<embedded>".to_owned(),
            ) {
                Ok(c) => c,
                Err(e) => {
                    error = Some(format!("Compilation error: {}", e));
                    return;
                }
            };

            let scope = vm.new_scope_with_builtins();
            vm.run_code_obj(code_obj, scope.clone()).unwrap();
            let func_obj = match scope.globals.get_item(&self.func_name, vm) {
                Ok(f) => f,
                Err(e) => {
                    error = Some(format!(
                        "Function '{}' not found in scope: {:?}",
                        self.func_name, e
                    ));
                    return;
                }
            };

            self.obj = Some(func_obj);
        });

        if let Some(err) = error {
            Err(err)
        } else {
            Ok(())
        }
    }

    pub fn call<T: rustpython_vm::TryFromObject + std::fmt::Debug>(
        &mut self,
        args: Vec<rustpython_vm::PyObjectRef>,
    ) -> Result<T, String> {
        if self.obj.is_none() {
            panic!("Function has not been compiled");
        }

        let mut output: Option<T> = None;
        let mut error: Option<String> = None;
        self.interpreter
            .enter(|vm| match self.obj.as_ref().unwrap().call(args, vm) {
                Ok(result) => {
                    let result = result.try_into_value::<T>(vm).unwrap();
                    output = Some(result);
                }
                Err(e) => {
                    error = Some(format!("Function call error: {:?}", e));
                }
            });

        match (error, output) {
            (Some(err), _) => Err(err),
            (None, Some(out)) => Ok(out),
            (None, None) => Err("No error and no output".to_string()),
        }
    }

    pub fn as_int<
        T: Into<rustpython_vm::compiler::parser::ast::bigint::BigInt> + num_traits::ToPrimitive,
    >(
        &self,
        value: T,
    ) -> rustpython_vm::PyObjectRef {
        self.interpreter.enter(|vm| vm.ctx.new_int(value).into())
    }

    pub fn as_str<T: Into<rustpython_vm::builtins::PyStr>>(
        &self,
        value: T,
    ) -> rustpython_vm::PyObjectRef {
        self.interpreter.enter(|vm| vm.ctx.new_str(value).into())
    }

    pub fn as_list(&self, values: Vec<String>) -> rustpython_vm::PyObjectRef {
        self.interpreter.enter(|vm| {
            let vals: Vec<rustpython_vm::PyObjectRef> = values
                .into_iter()
                .map(|v| vm.ctx.new_str(v).into())
                .collect();
            vm.ctx.new_list(vals).into()
        })
    }

    pub fn must_dict(&self, keys: &[String], values: Vec<String>) -> rustpython_vm::PyObjectRef {
        if keys.len() != values.len() {
            panic!(
                "Keys and values length mismatch: {} vs {}",
                keys.len(),
                values.len()
            );
        }

        self.interpreter.enter(|vm| {
            let dict = vm.ctx.new_dict();
            for (k, v) in keys.iter().zip(values.into_iter()) {
                let val = vm.ctx.new_str(v);
                dict.set_item(k, val.into(), vm)
                    .expect("Failed to set item in Python dict");
            }
            dict.into()
        })
    }

    pub fn add_all_upstream_code(&mut self, node_id: u32, state: &DataState) {
        let upstream_code = state.get_all_func_code(node_id);
        for code in upstream_code {
            self.add_code(code);
        }
    }
}

impl std::fmt::Debug for ScriptBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScriptBuilder")
            .field("func_name", &self.func_name)
            .field("code", &self.code)
            .finish()
    }
}

#[allow(dead_code)]
fn test_python() -> Result<(), String> {
    let mut builder = ScriptBuilder::new_no_code("my_func");
    builder.add_code(
        r#"
def my_func(x):
    return x * 2
"#,
    );
    builder.compile()?;
    let args = vec![builder.as_int(21)];
    builder.call::<i32>(args)?;

    let mut builder = ScriptBuilder::new_no_code("my_func");
    builder.add_code(
        r#"
def my_func(x):
    return "Hello " + x
"#,
    );
    builder.compile()?;
    let args = vec![builder.as_str("World")];
    builder.call::<String>(args)?;

    Ok(())
}
