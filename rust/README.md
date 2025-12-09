## Run tests
```
cd ./rust
cargo test
```
Or run a specific test (minimal_filter) with a log level (trace) and don't suppress output (--nocapture).
```
cd ./rust
RUST_LOG=trace cargo test --test minimal_filter -- --nocapture
```

## Build for cmd line
Build rust binary by simply:
```
cd ./rust
cargo build
```
or run the rust binary:
```
cd ./rust
cargo run
```
Can enable debugging using the below command or similar. Uses crates log and env_logger, which specifies five levels: error, warn, info, debug, and trace.
```
cd ./rust
RUST_LOG=trace cargo run
```

## Build for web assembly
Building the rust library (web assembly) is a little more involved. The simple commands (from Makefile) are:
```
make build-rs
make cp-pkg
```

### More Details
RustPython doesn't support wasm-bindgen by default (or at least it didn't when I wrote this) so we have to modify it a little by turning flags on. My process for figuring out the build was: try to run a command; read the error; read rustpython-vm's Cargo.toml; look at documentation (especially getrandom and rustpython-vm); repeat. This is my eventual build process:
```
# add the below line to ./RustPython/vm/Cargo.toml under [features]:
custom = ["compiler", "wasmbind", "stdio", "getrandom/wasm_js"]
```
```
# then build by running:
cd ./rust
RUSTFLAGS='--cfg getrandom_backend="wasm_js"' wasm-pack build --target web --features "rustpython-vm/custom"
```
That should create a bunch of files in ./rust/pkg, which need to be copied over to ./react/src/wasm so that Vite can see them and has permission to read them. The only required files are:
```
small_data_bg.wasm
small_data.js
```
Then we should be able to run the frontend (see it's README)

## Execution plan

After the JSON configuration file is parsed and validated, the next step is to build an execution queue. This queue, and it's subsequent execution, is optimized for minimal memory usage and possible future multi-threading. 

The initial queue is built by inserting all the nodes, top-down. So the vertically topmost node will be executed first, followed by the second, and so on all the way down to the bottom. Note that behaviour is unspecified if two nodes share the exact same y-value (vertical position). This simple initial-queue-population algorithm offloads a lot of complexity onto the user.

Great, we have a queue of nodes. What's next? Well, lets create a `DataState` object for sharing state between nodes. Then it's time to enter the Main Loop. 

The Main Loop does a couple things:
1. Pop the first node off of the execution queue. If no node found, exit Main Loop. Else move on to step #2.
2. Call the node's `exec` function with a mutable reference to the `DataState` object.
3. Check the `Result<bool, String>` returned from this call.
- If `Ok(true)` then go to step 4
- If `Ok(false)` then push this node back onto the queue (FIFO style), go to step 4. 
- If `Err(msg)` then print the message and exit the entire program with code 3
4. Run some assertions, maybe clean up the buffers, then loop back to step 1.

That's pretty much the whole thing. Let's talk more about these buffers that may be cleaned, which are technically `LinkQueue`s.

Every `LinkQueue` has:
- a 'closed' boolean
- a `VecDeque` of file data
- some number of read pointers

The idea is that every output port has a dedicated `LinkQueue`. One node writes files to the `VecDeque`, and any number of nodes can read from it, one file at a time. All read pointers are established on queue creation, so if a file has been read by all pointers, then that file can be dropped (this is what happens during 'maybe clean up the buffers' in step 4 of the Main Loop). The writer node sets the 'closed' boolean when it has no more data to process.

All data in the VecDeque is read only. When a reader node comes along, it makes a copy of the data, transforms it in some way, then writes this copy to another LinkQueue. 

This data structure, and the Main Loop execution, have some nice implications:
1. The Main Loop will keep executing until all nodes have processed all the data
2. It doesn't matter how complex the graph is; data integrity is always maintained
3. The read-only nature of a file (once written) is very easy to reason about
4. The single-writer multiple-reader design is identical to a RWLock
5. A single file can traverse through all nodes pretty quickly. It will then be dropped on the next 'clean buffer' of the Main Loop. This prevents memory from ballooning too large if many many files are to be processed. 

`LinkQueue`s are held in `DataState`. `LinkQueues` are built during a call to `exec`. The read pointers are all instantiated when the LinkQueue is first created, and are based off the original Graph. If a node tries to read from a LinkQueue but no suitable read pointer is found, that's a runtime error. This prevents rogue nodes from reading data they're not supposed to. If a node requests a LinkQueue for a port that doesn't exist or has no links attached to it (so no nodes will ever read from it), then it is created, but writes are never actually written. So theoretically a rogue node could create a bunch of LinkQueues. They would be empty, but still take up memory. I should guard against this.

