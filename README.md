# Small Data

## TODO
- [ ] use Electron to build an desktop app, based on js. It doesn't actually run anything, just generates a json file. Or maybe Tauri. Start with two separate things though.
- [ ] add doc comments (rustdoc)

# Architecture
Nodes are stateless after initialization; all the data they need is read in during set up, and not modified after. During execution, all state is handled by StateData. Nodes can output two types of data: a csv 'file', or some lua code (or nothing at all, like in the case of output directory (which writes data to disk)).
