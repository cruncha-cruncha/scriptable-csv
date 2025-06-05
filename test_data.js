let f = {
  get_access_func: () => () => {},
  read_data: () => {},
  write_data: () => {},
};

{
  // function definitions go in here
  const funcs = {
    func1: {
      node_id: 1,
      params: ["arg1", "arg2"],
      func: (f, arg1, arg2) => {
        // function logic here (aka the body)
        return `func1 called with ${arg1} and ${arg2}`;
      },
    },
  };

  // for debugging and function access control
  const node_info = {
    1: {
      allowed: ["func1"],
      genus: "row_filter",
      position: {
        x: 100,
        y: 200,
      },
    },
  };

  const node_error_location = (node_id) => {
    return `a ${node_info[node_id].genus} node, at position (${node_info[node_id].position.x}, ${node_info[node_id].position.y})`;
  }

  f.get_access_func = (caller_id) => {
    return (func_name, ...args) => {
      if (typeof func_name !== "string") {
        throw new Error(
          `First argument to f is type "${typeof func_name}", must be type "string". In ${node_error_location(caller_id)}.`
        );
      }

      if (!node_info[caller_id].allowed.includes(func_name)) {
        throw new Error(
          `Unknown function "${func_name}", in ${node_error_location(caller_id)}.`
        );
      }

      const func = funcs[func_name];

      if (func.params.length !== args.length) {
        throw new Error(
          `Function "${func_name}" expects ${func.params.length} arguments, but got ${args.length}. In ${node_error_location(caller_id)}.`
        );
      }

      return func.func(f(func.node_id), ...args);
    };
  };
}

{
  // execute node 1
  // make sure we encapsulate within a function, so we can hide f
  // func(f.get_access_func(1));
}
