import { Overlay } from "./overlay/Overlay";
import { Canvas } from "./canvas/Canvas";
import { useStore as useNewNodeStore } from "./overlay/QuickNodes";
import { useStore as useCanvasStore } from "./canvas/Canvas";

export const App = () => {
  const newNode = useNewNodeStore((s) => s.newNode);
  const setNewNode = useNewNodeStore((s) => s.setNewNode);
  const addNode = useCanvasStore((s) => s.addNode);

  const handleMouseMove = (e) => {
    // if there is a new node, move it
    if (newNode !== null) {
      setNewNode({ ...newNode, x: e.clientX - 16, y: e.clientY - 16 });
    }
  };

  const handleMouseUp = (e) => {
    // if we're moving a new node, drop it
    if (newNode !== null) {
      setNewNode(null);
      // TODO: unless it's over the garbage, in which case don't add it
      const center = {
        x: window.innerWidth,
        y: window.innerHeight,
      };
      const distance = Math.hypot(center.x - e.clientX, center.y - e.clientY);
      if (distance <= 100) {
        return;
      }
      addNode(newNode);
    }
  };

  return (
    <div
      onMouseMove={handleMouseMove}
      onMouseUp={handleMouseUp}
      className="relative h-screen w-full text-stone-950 dark:text-stone-50">
      <Overlay />
      <Canvas />
    </div>
  );
};
