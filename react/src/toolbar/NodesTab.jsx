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
      <ol>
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
    output.push(
      <NodeInfo key={kind} kind={kind} name={info.name}>
        <NodeExplanation
          desc={info.shortDesc}
          more={
            <>
              <p>{info.longDesc}</p>
              {info.example && (
                <p>
                  <strong>Example:</strong>{" "}
                  <a
                    href={`?example=${info.example}`}
                    target="_blank"
                    rel="noopener noreferrer">
                    {info.example}
                  </a>
                </p>
              )}
              {renderPortsInfo({ kind })}
            </>
          }
        />
      </NodeInfo>,
    );
  }

  return <div className="m-2 mt-0 flex flex-col gap-2">{output}</div>;
};

const NodeInfo = ({ kind, name, children }) => {
  const refs = useContext(RefContext);
  const NewNodeButton = ({ nodeType, text }) => (
    <button
      className={"cursor-pointer px-2"}
      onClick={() => makeNewNode({ refs, kind: nodeType })}>
      {text}
    </button>
  );

  return (
    <div className="my-1">
      <div className="flex items-start justify-between">
        <p>
          {kind} - {name}
        </p>
        <NewNodeButton nodeType={kind} text="+" />
      </div>
      {children}
    </div>
  );
};

const NodeExplanation = ({ desc, more }) => {
  const [showMore, setShowMore] = useState(false);
  return (
    <>
      {!showMore && (
        <>
          <p>{desc}</p>
          <p className="cursor-pointer" onClick={() => setShowMore(true)}>
            [show more]
          </p>
        </>
      )}
      {showMore && (
        <>
          <p>{desc}</p>
          <div>{more}</div>
          <p className="cursor-pointer" onClick={() => setShowMore(false)}>
            [show less]
          </p>
        </>
      )}
    </>
  );
};

export const getNodeInfo = ({ kind }) => {
  switch (kind) {
    case "A":
      return {
        name: "row Append",
        shortDesc:
          "Combine multiple csv files into one. Will fire once for every file attached to the top right node, appending all files attached to the top left node.",
        longDesc: "",
        example: "",
      };
    case "C":
      return {
        name: "column Clone",
        shortDesc:
          "Clones all the columns specified by the file in the right middle port.",
        longDesc:
          "If input file has column headers 'A', 'B', and 'C', and control input file has headers 'B', then the output file will have headers 'A', 'B', 'C', and 'B_clone'. It's a runtime error if the control input file contains headers not present in the input file.",
        example: "column-clone",
      };
    case "D":
      return {
        name: "column reorDer",
        shortDesc:
          "Can also delete columns. Reorders columns based on the file passed into the right middle port.",
        longDesc:
          "If input file has headers 'A', 'B', and 'C', and control input file has headers 'B' and 'A', then the output file will have headers 'B' and 'A'. It's a runtime error if the control file input contains headers not present in the input file.",
        example: "",
      };
    case "E":
      return {
        name: "column rEname",
        shortDesc: "Renames all columns.",
        longDesc:
          "If input file has headers 'A' and 'B', and control input file has headers 'C' and 'D', then the output file will have headers 'D' and 'C'. It's a runtime error if the input file has more or less columns than the control file.",
        example: "",
      };
    case "F":
      return {
        name: "row Filter",
        shortDesc:
          "Filters rows based on the criteria specified by the file in the right middle port.",
        longDesc:
          "Left output contains rows that DO match the filter criteria, right output contains rows that DO NOT match the filter criteria.",
        example: "",
      };
    case "f":
      return {
        name: "input function",
        shortDesc: "Allows the user to specify re-usable Python code snippets.",
        longDesc: "Watch out for name collisions.",
        example: "",
      };
    case "I":
      return {
        name: "Input files",
        shortDesc:
          "Reads a single csv file from disk, or all csv files in a directory. File path must be relative.",
        longDesc:
          "If reading all csv files from a directory, the output is multi-shot. Otherwise, output is single-shot.",
        example: "",
      };
    case "L":
      return {
        name: "input Literal",
        shortDesc: "A literal csv file specified by the user.",
        longDesc: "Output is always single-shot.",
        example: "",
      };
    case "M":
      return {
        name: "row Merge",
        shortDesc:
          "Merges multiple rows into a single row. Unique combinations of values under some headers are preserved.",
        longDesc:
          "If input file has column headers 'A', 'B', and 'C', and control input file has headers 'A' and 'B', then the output file will group all rows with a unique (A,B). The function 'merge' will be called at least once with the values 'C' for header and an array of all the values in column C with the same (A,B). See example for more details.",
        example: "",
      };
    case "N":
      return {
        name: "column Number",
        shortDesc:
          "Creates a new 'number' column, enumerating the rows, starting from 1.",
        longDesc:
          "The new 'number' column will always be the first column in the output file.",
        example: "",
      };
    case "O":
      return {
        name: "Output directory",
        shortDesc:
          "Save files to disk. Always specified as a relative directory.",
        longDesc:
          "File name collisions may be a runtime error, depending on the OS and node settings.",
        example: "",
      };
    case "S":
      return {
        name: "row Sort",
        shortDesc: "Sorts rows.",
        longDesc: "Not guaranteed to be stable.",
        example: "",
      };
    case "X":
      return {
        name: "special cross product",
        shortDesc:
          "Takes the 'cross product' of two tables, but only matches rows matching some criteria.",
        longDesc:
          "Output file contains headers from the left input file followed by headers from the right input file. For every row in the left input file, loops through every row in the right input file.",
        example: "",
      };
    case "Y":
      return {
        name: "column sYnthesize",
        shortDesc:
          "Creates a new column based on all existing values in that row.",
        longDesc:
          "New column is always the last column in the output file headers.",
        example: "",
      };
    default:
      return {
        name: "",
        shortDesc: "",
        longDesc: "",
        example: "",
      };
  }
};
