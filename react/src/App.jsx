import { useRef, createContext } from "react";
import { Overlay } from "./overlay/Overlay";
import { Canvas } from "./canvas/Canvas";
import { useStore as useNewNodeStore } from "./overlay/QuickNodes";
import { useStore as useCanvasStore } from "./canvas/CanvasStore";

export const RefContext = createContext(null);

export const App = () => {
  const newNode = useNewNodeStore((s) => s.newNode);
  const setNewNode = useNewNodeStore((s) => s.setNewNode);
  const addNode = useCanvasStore((s) => s.addCanvasNode);
  const overlayRef = useRef();
  const newNodeRef = useRef();
  const trashRef = useRef();
  const canvasRef = useRef();

  const handleMouseMove = (e) => {
    // if there is a new node, move it
    if (newNode !== null) {
      setNewNode({ ...newNode, x: e.clientX - 16, y: e.clientY - 16 });
    }
  };

  const handleMouseUp = (e) => {
    console.log("handle mouse up in app")
    // if we're moving a new node, drop it
    if (newNode !== null) {
      setNewNode(null);
      // if over the garbage, don't create it
      const rect = trashRef.current.getBoundingClientRect();
      const center = {
        x: (rect.left + rect.right) / 2,
        y: (rect.top + rect.bottom) / 2,
      };
      const distance = Math.hypot(center.x - e.clientX, center.y - e.clientY);
      if (distance <= 100) {
        return;
      }
      // if over the overlay, don't create it
      if (overlayRef.current) {
        const rect = overlayRef.current.getBoundingClientRect();
        if (e.clientX >= rect.left
          && e.clientX <= rect.right
          && e.clientY >= rect.top
          && e.clientY <= rect.bottom) {
          return;
        }
      }
      addNode(newNode);
    }
  };

  return (
    <RefContext value={{ overlayRef, newNodeRef, trashRef, canvasRef }}>
      <div
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        className="relative h-screen w-full text-stone-950 dark:text-stone-50">
        <Overlay />
        <Canvas />
      </div>
    </RefContext>
  );
};
