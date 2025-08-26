import { useEffect, useContext } from "react";
import { create } from "zustand";
import { RefContext } from "../App";
import { useStore as useCanvasStore } from "../canvas/CanvasStore";

export const useStore = create((set) => ({
  newNode: null,
  setNewNode: (newNode) => set({ newNode }),
}));

export const QuickNodes = () => {
  const newNode = useStore((s) => s.newNode);
  const setNewNode = useStore((s) => s.setNewNode);
  const { toolbarRef, newNodeRef } = useContext(RefContext);
  const setShowTrash = useCanvasStore((s) => s.setShowTrash);

  const handleMouseDown = (e, nodeType) => {
    console.log("mouse down on node type:", nodeType);
    setNewNode({ kind: nodeType, x: e.clientX - 16, y: e.clientY - 16 });
    setShowTrash(true);
    if (toolbarRef.current) {
      toolbarRef.current.classList.add("pointer-events-none");
    }
  };

  const NodeButton = ({ nodeType }) => (
    <button
      className={
        "cursor-pointer"
        + (newNode?.kind === nodeType ?
          " bg-sky-950 text-stone-50 dark:bg-stone-50 dark:text-stone-950"
        : "")
      }
      onMouseDown={(e) => handleMouseDown(e, nodeType)}>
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
  }, [newNode]);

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
