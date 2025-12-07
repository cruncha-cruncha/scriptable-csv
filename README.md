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

# Building
Can build rust binary by simply:
```
cd ./rust
cargo build
```
or run the rust binary:
```
cd ./rust
cargo run
# and it should provide some intelligible responses. Can enable debugging using the below command or similar
RUST_LOG=trace cargo run
```
Building the rust library (web assembly) is a little more involved. The simple commands (from Makefile) are:
```
make build-rs
make cp-pkg
```
RustPython doesn't support wasm-bindgen by default (or at least it didn't when I wrote this) so we have to modify it a little by turning flags on. My process for figuring out the build was: try to run a command; read the error; read vm's Cargo.toml; look at documentation (especially getrandom and rustpython-vm); repeat. This is my eventual build process:
```
# add the below line to ./RustPython/vm/Cargo.toml under [features]:
# custom = ["compiler", "wasmbind", "stdio", "getrandom/wasm_js"]
# then build by running:
cd ./rust
RUSTFLAGS='--cfg getrandom_backend="wasm_js"' wasm-pack build --target web --features "rustpython-vm/custom"
```
That should create a bunch of files in ./rust/pkg, which need to be copied over to ./react/src/wasm so that Vite can see them and has permission to read them. The only required files are:
```
small_data_bg.wasm
small_data.js
```
Then we should be able to run the frontend:
```
cd ./react
nvm use
pnpm dev
```