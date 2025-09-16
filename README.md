# Small Data

## TODO
- [ ] create a frontend for building the config graphically
- [ ] add rustdoc comments
- [ ] use Tauri to package this whole thing into a desktop app

This is just a worse version of https://github.com/dathere/qsv


## Run a specific test
Run a specific test (minimal_filter) with a log level (trace) and don't suppress output (--nocapture).
```
RUST_LOG=trace cargo test --test minimal_filter -- --nocapture
```

# Architecture
Nodes are stateless after initialization; all the data they need is read in during set up, and not modified after. During execution, all state is handled by StateData. Nodes can output two types of data: a csv 'file', or some lua code (or nothing at all, like in the case of output directory (which writes data to disk)).