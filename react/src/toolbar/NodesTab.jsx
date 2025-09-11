import { useContext } from "react";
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

export const NodesTab = () => {
  return (
    <div className="m-2 mt-0 flex flex-col gap-2">
      <NodeInfo kind="A" name="row Append">
        <p>
          Combine multiple csv files into one. Will fire once for every file
          attached to the top right node, appending all files attached to the
          top right node.
        </p>
      </NodeInfo>
      <NodeInfo kind="C" name="column Clone">
        <p>
          Clones all the columns specified by the file in the right middle port.
        </p>
      </NodeInfo>
      <NodeInfo kind="D" name="column reorDer">
        <p>
          Also deletes columns. Reorders columns based on the file passed into
          the right middle port.
        </p>
      </NodeInfo>
      <NodeInfo kind="E" name="column rEname">
        <p>
          Renames the column specified by the file in the right middle port.
        </p>
      </NodeInfo>
      <NodeInfo kind="F" name="row Filter">
        <p>
          Filters rows based on the criteria specified by the file in the right
          middle port.
        </p>
      </NodeInfo>
      <NodeInfo kind="f" name="input function">
        <p>A function that takes input from the user or another source.</p>
      </NodeInfo>
      <NodeInfo kind="I" name="Input files">
        <p>A function that takes input from the user or another source.</p>
      </NodeInfo>
      <NodeInfo kind="L" name="input Literal">
        <p>A literal value specified by the user.</p>
      </NodeInfo>
      <NodeInfo kind="M" name="row Merge">
        <p>Merges multiple rows into a single row.</p>
      </NodeInfo>
      <NodeInfo kind="N" name="column Number">
        <p>Creates a column that contains only numeric values.</p>
      </NodeInfo>
      <NodeInfo kind="O" name="Output directory">
        <p>The directory where output files will be saved.</p>
      </NodeInfo>
      <NodeInfo kind="S" name="row Sort">
        <p>Sorts rows based on the criteria specified by the user.</p>
      </NodeInfo>
      <NodeInfo kind="X" name="special cross product">
        <p>
          Takes the cross product of two tables, creating a new table that
          contains all possible combinations of rows from the input tables.
        </p>
      </NodeInfo>
      <NodeInfo kind="Y" name="column sYnthesize">
        <p>
          Combines multiple columns into a single column, applying a specified
          transformation to the values.
        </p>
      </NodeInfo>
    </div>
  );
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
