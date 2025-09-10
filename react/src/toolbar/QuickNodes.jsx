import { useEffect, useContext } from "react";
import { create } from "zustand";
import { RefContext, withinTrashZone } from "../App";
import { useStore as useCanvasStore } from "../canvas/CanvasStore";
import { makePortsForNode } from "../canvas/ports";
import { makeDefaultDetails } from "../canvas/details";

export const useStore = create((set) => ({
  newNode: null,
  setNewNode: (newNode) => set({ newNode }),
}));

const handleMouseDown = ({ e, kind }) => {
  console.log("mouse down on node kind:", kind);
  useStore.setState({
    newNode: { kind, x: e.clientX - 16, y: e.clientY - 16 },
  });
  useCanvasStore.setState({ showTrash: true });
};

export const handleMouseMove = ({ e }) => {
  if (!useStore.getState().newNode) return;
  const { clientX, clientY } = e;
  useStore.setState((s) => ({
    newNode: { ...s.newNode, x: clientX - 16, y: clientY - 16 },
  }));
};

export const handleMouseUp = ({ refs }) => {
  const newNode = useStore.getState().newNode;
  if (!newNode) return;
  useCanvasStore.setState({ showTrash: false });
  if (withinTrashZone({ x: newNode.x + 16, y: newNode.y + 16, ...refs })) {
    useStore.setState({ newNode: null });
    return;
  }
  useCanvasStore.setState((s) => {
    const nextId = Math.max(-1, ...Object.keys(s.nodes)) + 1;
    const nodeState = {
      id: nextId,
      kind: newNode.kind,
      x: (newNode.x - 16 * (s.zoom - 1)) / s.zoom + s.translation.x,
      y: (newNode.y - 16 * (s.zoom - 1)) / s.zoom + s.translation.y,
      details: makeDefaultDetails({ kind: newNode.kind }),
      ports: makePortsForNode({
        kind: newNode.kind,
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
  useStore.setState({ newNode: null });
};

export const QuickNodes = () => {
  const { newNodeRef } = useContext(RefContext);
  const newNode = useStore((s) => s.newNode);

  const NodeButton = ({ nodeType }) => (
    <button
      className={
        "cursor-pointer"
        + (newNode?.kind === nodeType ?
          " bg-sky-950 text-stone-50 dark:bg-stone-50 dark:text-stone-950"
        : "")
      }
      onMouseDown={(e) => handleMouseDown({ e, kind: nodeType })}>
      {nodeType}
    </button>
  );

  useEffect(() => {
    if (newNode && newNodeRef.current !== null) {
      newNodeRef.current.style.top = `${newNode.y}px`;
      newNodeRef.current.style.left = `${newNode.x}px`;
    } else if (newNode === null && newNodeRef.current !== null) {
      newNodeRef.current.style.top = `-100px`;
      newNodeRef.current.style.left = `-100px`;
    }
  }, [newNode, newNodeRef.current]);

  return (
    <>
      <div className="flex h-full flex-col gap-2 overflow-y-scroll">
        <NodeButton nodeType="A" />
        <NodeButton nodeType="C" />
        <NodeButton nodeType="D" />
        <NodeButton nodeType="E" />
        <NodeButton nodeType="F" />
        <NodeButton nodeType="f" />
        <NodeButton nodeType="I" />
        <NodeButton nodeType="L" />
        <NodeButton nodeType="M" />
        <NodeButton nodeType="N" />
        <NodeButton nodeType="O" />
        <NodeButton nodeType="S" />
        <NodeButton nodeType="X" />
        <NodeButton nodeType="Y" />
      </div>
      <div
        ref={newNodeRef}
        className="bg-sky-950 dark:bg-stone-50"
        style={{
          position: "absolute",
          width: "32px",
          height: "32px",
        }}
      />
    </>
  );
};
