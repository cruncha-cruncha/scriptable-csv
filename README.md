# Scriptable-CSV

## Idea
You have a bunch of CSV files, all the same schema, and want to do the same thing to all of them (add another column, sort, and then filter). How do you do this? Use [qsv](https://github.com/dathere/qsv). Scriptable-CSV was written for fun.

The idea is to first build a JSON configuration file, which can then tell a command line program what CSV files to read, what to do with them, and where to write the output. There are two parts to this program:

1. the frontend, written in React, which features a drag-and-drop interface for building a flowchart of execution. Each 'node' is a little square, and you can connect them up to do things. So for example one node is called "input" and let's you specify which CSV files to read. There can be as many inputs as you want. 
2. the command line script. Written in rust. This parses a JSON configuration file, and then attempts to run it. 

When building the configuration JSON on the UI, can validate by calling some wasm code compiled directly from the rust. You may still encounter errors at runtime.
