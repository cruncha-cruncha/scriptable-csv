import { useRef, createContext } from "react";
import { Toolbar } from "./toolbar/Toolbar";
import { Canvas } from "./canvas/Canvas";
import { useStore as useQuickNodeStore } from "./toolbar/QuickNodes";
import { useStore as useCanvasStore } from "./canvas/CanvasStore";

export const RefContext = createContext(null);

export const withinTrashZone = ({ x, y, trashRef, toolbarRef }) => {
  if (trashRef.current) {
    const rect = trashRef.current.getBoundingClientRect();
    const center = {
      x: (rect.left + rect.right) / 2,
      y: (rect.top + rect.bottom) / 2,
    };
    const distance = Math.hypot(center.x - x, center.y - y);
    // trash is 100px in radius
    if (distance <= 100) {
      return true;
    }
  }

  // the toolbar counts as a trash zone
  if (toolbarRef.current) {
    const rect = toolbarRef.current.getBoundingClientRect();
    if (
      x >= rect.left
      && x <= rect.right
      && y >= rect.top
      && y <= rect.bottom
    ) {
      return true;
    }
  }

  return false;
};

export const App = () => {
  const newNode = useQuickNodeStore((s) => s.newNode);
  const setNewNode = useQuickNodeStore((s) => s.setNewNode);
  const addNode = useCanvasStore((s) => s.addNode);
  const canvasCursor = useCanvasStore((s) => s.canvasCursor);
  const setCanvasCursor = useCanvasStore((s) => s.setCanvasCursor);
  const setShowTrash = useCanvasStore((s) => s.setShowTrash);
  const translateCanvas = useCanvasStore((s) => s.translate);
  const moveNode = useCanvasStore((s) => s.moveNode);
  const removeNode = useCanvasStore((s) => s.removeNode);

  const toolbarRef = useRef();
  const newNodeRef = useRef();
  const trashRef = useRef();
  const canvasRef = useRef();

  const handleMouseMove = (e) => {
    // if there is a new node, move it
    if (newNode !== null) {
      setNewNode({ ...newNode, x: e.clientX - 16, y: e.clientY - 16 });
    } else if (canvasCursor.is_down) {
      if (canvasCursor.on_node) {
        // update it's position
        moveNode({
          id: canvasCursor.on_node,
          dx: e.movementX,
          dy: e.movementY,
        });
      } else if (canvasCursor.on_port) {
        // TODO: draw a link
      } else if (canvasCursor.on_empty && !canvasCursor.with_shift) {
        translateCanvas({ dx: e.movementX, dy: e.movementY });
      } else if (canvasCursor.on_empty && canvasCursor.with_shift) {
        // TODO: draw a box
      }
    }
  };

  const handleMouseUp = (e) => {
    console.log("handle mouse up in app");

    // always remove pointer-events-none
    if (toolbarRef.current) {
      toolbarRef.current.classList.remove("pointer-events-none");
    }

    // always hide trash
    setShowTrash(false);

    // set up_at
    if (canvasCursor.is_down) {
      setCanvasCursor({ ...canvasCursor, up_at: e.timeStamp, is_down: false });
    }

    // TODO: if up_at was recent and we're on_node, open node details

    // if we're moving a new node, drop it
    if (newNode !== null) {
      setNewNode(null);
      if (
        !withinTrashZone({
          x: e.clientX,
          y: e.clientY,
          trashRef,
          toolbarRef,
        })
      ) {
        addNode(newNode);
      }
    } else if (canvasCursor.is_down) {
      if (canvasCursor.on_node) {
        if (
          withinTrashZone({ x: e.clientX, y: e.clientY, trashRef, toolbarRef })
        ) {
          console.log("deleting node:", canvasCursor.on_node);
          removeNode(canvasCursor.on_node);
        }
      } else if (canvasCursor.on_port) {
        // TODO: if over another port, draw it
      } else if (canvasCursor.on_empty && !canvasCursor.with_shift) {
        // do nothing
      } else if (canvasCursor.on_empty && canvasCursor.with_shift) {
        // TODO: select all nodes within the box
      }
    }
  };

  const handleMouseOut = (e) => {
    if (!newNode) {
      setShowTrash(false);
    }
    setCanvasCursor({
      ...canvasCursor,
      is_down: false,
    });
  };

  return (
    <RefContext value={{ toolbarRef, newNodeRef, trashRef, canvasRef }}>
      <div
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseOut={handleMouseOut}
        className="relative h-screen w-full text-stone-950 dark:text-stone-50">
        <Toolbar />
        <Canvas />
      </div>
    </RefContext>
  );
};
