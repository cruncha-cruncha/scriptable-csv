import { useContext, useState } from "react";
import { RefContext } from "../App";
import { useStore as useCanvasStore } from "../canvas/CanvasStore";
import { makeDefaultDetails } from "../canvas/details";
import { makePortsForNode } from "../canvas/ports";

export const makeNewNode = ({ refs, kind }) => {
  const canvasRect = refs.canvasRef.current.getBoundingClientRect();
  const toolbarRect = refs.toolbarRef.current.getBoundingClientRect();
  const midY = canvasRect.top + canvasRect.height / 2;
  const midX = toolbarRect.right + (canvasRect.right - toolbarRect.right) / 2;

  useCanvasStore.setState((s) => {
    const nextId = Math.max(-1, ...Object.keys(s.nodes)) + 1;
    const nodeState = {
      id: nextId,
      kind: kind,
      x: (midX - 16 * s.zoom) / s.zoom + s.translation.x,
      y: (midY - 16 * s.zoom) / s.zoom + s.translation.y,
      details: makeDefaultDetails({ kind }),
      ports: makePortsForNode({
        kind,
      }),
    };

    return {
      nodes: {
        ...s.nodes,
        [nextId]: nodeState,
      },
      visible: {
        ...s.visible,
        nodes: [...s.visible.nodes, nodeState],
      },
    };
  });
};

export const renderPortsInfo = ({ kind }) => {
  const ports = makePortsForNode({ kind });
  const orderedPorts = Object.values(ports).sort((a, b) => a.num - b.num);
  return (
    <>
      <p>Ports:</p>
      <ol className="px-2">
        {orderedPorts.map((port) => (
          <li key={port.num}>
            {port.num} - {port.slot} - {port.content} {port.connection}
          </li>
        ))}
      </ol>
    </>
  );
};

export const NodesTab = () => {
  const output = [];
  const nodeKinds = [
    "A",
    "C",
    "D",
    "E",
    "F",
    "f",
    "I",
    "L",
    "M",
    "N",
    "O",
    "S",
    "X",
    "Y",
  ];

  for (const kind of nodeKinds) {
    const info = getNodeInfo({ kind });
    if (!info.name) {
      continue;
    }
    output.push(<NodeInfo key={kind} kind={kind} />);
  }

  return (
    <div className="m-2 mt-0 flex flex-col gap-4">
      <p className="mr-1 mb-1">
        Click '+' to add a node onto the canvas. Scroll to zoom. Click and drag
        on empty space to pan. Click and drag on a node to move it. Drop a node
        inside any red-bordered area to delete it. Double click on a node to
        view or update it's settings.
      </p>
      {output}
    </div>
  );
};

const NodeInfo = ({ kind }) => {
  const refs = useContext(RefContext);
  const info = getNodeInfo({ kind });

  return (
    <div className="">
      <div className="flex items-start justify-between">
        <p className="font-bold">
          {kind} - {info.name}
        </p>
        <button
          className="cursor-pointer px-2"
          onClick={() => makeNewNode({ refs, kind })}>
          +
        </button>
      </div>
      <p className="mr-1">{info.description}</p>
    </div>
  );
};

export const getNodeInfo = ({ kind }) => {
  switch (kind) {
    case "A":
      return {
        name: "row Append",
        description:
          "Combine multiple csv files into one. Will fire once for every file attached to the top right node, appending all files attached to the top left node.",
      };
    case "C":
      return {
        name: "column Clone",
        description:
          "Clones all the columns specified by the file in the right middle port. If input file has column headers 'A', 'B', and 'C', and control input file has headers 'B', then the output file will have headers 'A', 'B', 'C', and 'B_clone'. It's a runtime error if the control input file contains headers not present in the input file.",
      };
    case "D":
      return {
        name: "column reorDer",
        description:
          "Can also delete columns. Reorders columns based on the file passed into the right middle port. If input file has headers 'A', 'B', and 'C', and control input file has headers 'B' and 'A', then the output file will have headers 'B' and 'A'. It's a runtime error if the control file input contains headers not present in the input file.",
      };
    case "E":
      return {
        name: "column rEname",
        description:
          "Renames all columns. If input file has headers 'A' and 'B', and control input file has headers 'C' and 'D', then the output file will have headers 'D' and 'C'. It's a runtime error if the input file has more or less columns than the control file.",
      };
    case "F":
      return {
        name: "row Filter",
        description:
          "Filters rows based on the criteria specified by the file in the right middle port. Left output (port 2) contains rows that DO match the filter criteria, right output (port 3) contains rows that DO NOT match the filter criteria.",
      };
    case "f":
      return {
        name: "input function",
        description:
          "Allows the user to specify re-usable Python code snippets. Watch out for name collisions.",
      };
    case "I":
      return {
        name: "Input files",
        description:
          "Reads a single csv file from disk, or all csv files in a directory. File path must be relative. If reading all csv files from a directory, the output is multi-shot. Otherwise, output is single-shot.",
      };
    case "L":
      return {
        name: "input Literal",
        description:
          "A literal csv file specified by the user. Output is always single-shot.",
      };
    case "M":
      return {
        name: "row Merge",
        description:
          "Merges multiple rows into a single row. Unique combinations of values under some headers are preserved. If input file has column headers 'A', 'B', and 'C', and control input file has headers 'A' and 'B', then the output file will group all rows with a unique (A,B). The function 'merge' will be called at least once with the values 'C' for header and an array of all the values in column C with the same (A,B). See example for more details.",
      };
    case "N":
      return {
        name: "column Number",
        description:
          "Creates a new 'number' column, enumerating the rows, starting from 1. The new 'number' column will always be the first column in the output file.",
      };
    case "O":
      return {
        name: "Output directory",
        description:
          "Save files to disk. Always specified as a relative directory. File name collisions may be a runtime error, depending on the OS and node settings.",
      };
    case "S":
      return {
        name: "row Sort",
        description: "Sorts rows. Not guaranteed to be stable.",
      };
    case "X":
      return {
        name: "special cross product",
        description:
          "Takes the 'cross product' of two tables, but only matches rows matching some criteria. Output file contains headers from the left input file followed by headers from the right input file. For every row in the left input file, loops through every row in the right input file.",
      };
    case "Y":
      return {
        name: "column sYnthesize",
        description:
          "Creates a new column based on all existing values in that row. New column is always the last column in the output file headers.",
      };
    default:
      return {
        name: "",
        description: "",
      };
  }
};
