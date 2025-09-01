import { useRef, createContext } from "react";
import { Toolbar } from "./toolbar/Toolbar";
import {
  Canvas,
  handleMouseMove as handleCanvasMouseMove,
  handleMouseUp as handleCanvasMouseUp,
  handleMouseOut as handleCanvasMouseOut,
} from "./canvas/Canvas";
import {
  handleMouseMove as handleNewNodeMouseMove,
  handleMouseUp as handleNewNodeMouseUp,
} from "./toolbar/QuickNodes";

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
  const toolbarRef = useRef();
  const newNodeRef = useRef();
  const trashRef = useRef();
  const canvasRef = useRef();

  const handleMouseMove = (e) => {
    handleNewNodeMouseMove(e, { trashRef, toolbarRef, newNodeRef, canvasRef });
    handleCanvasMouseMove(e, { trashRef, toolbarRef, newNodeRef, canvasRef });
  };

  const handleMouseUp = (e) => {
    handleNewNodeMouseUp(e, { trashRef, toolbarRef, canvasRef, newNodeRef });
    handleCanvasMouseUp(e, { trashRef, toolbarRef, canvasRef, newNodeRef });
  };

  const handleMouseOut = (e) => {
    if (e.currentTarget.contains(e.relatedTarget)) return;
    handleCanvasMouseOut();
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
