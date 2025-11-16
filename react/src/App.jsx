import { useRef, createContext, useEffect, use } from "react";
import { Toolbar, useStore as useToolbarStore } from "./toolbar/Toolbar";
import { create } from "zustand";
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

export const useExampleStore = create((set) => ({
  exampleStatus: "pending", // 'pending' | 'fetching' | 'error' | 'loaded' | 'resolved'
  exampleName: null,
  exampleData: null,
}));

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
  const refs = { trashRef, toolbarRef, newNodeRef, canvasRef };
  const setActiveTab = useToolbarStore((s) => s.setActiveTab);

  useEffect(() => {
    useExampleStore.setState({ exampleStatus: "pending" });
    const example = new URL(location.href).searchParams.get("example");
    if (!example) {
      useExampleStore.setState({ exampleStatus: "resolved" });
      return;
    }

    const name = `${example}.json`;
    useExampleStore.setState({ exampleStatus: "fetching", exampleName: name });
    fetch(`/csv-examples/${name}`, { method: "GET" })
      .then((res) => {
        if (res.status === 200) {
          return res.json();
        } else {
          throw new Error("Failed to fetch example");
        }
      })
      .then((data) => {
        useExampleStore.setState({ exampleStatus: "loaded", exampleData: data });
        setActiveTab("file");
      })
      .catch(() => {
        useExampleStore.setState({ exampleStatus: "error" });
      });
  }, []);

  const handleMouseMove = (e) => {
    handleNewNodeMouseMove({ e, refs });
    handleCanvasMouseMove({ e, refs });
  };

  const handleMouseUp = (e) => {
    handleNewNodeMouseUp({ e, refs });
    handleCanvasMouseUp({ e, refs });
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
