import { useRef, useEffect, useState } from "react";
import { create } from "zustand";
import { useDarkMode } from "../overlay/useDarkMode";
import { useOverlayCollapse } from "../overlay/Overlay";
import { useStore as useNewNodeStore } from "../overlay/QuickNodes";

export const WHITE = "oklch(98.5% 0.001 106.423)";
export const DARK_BLUE = "oklch(29.3% 0.066 243.157)";
export const BLACK = "oklch(14.7% 0.004 49.25)";

// where to keep node details?
// where to keep node type?

export const useStore = create((set) => ({
  // these are the "original coordinates"
  // canvas coordinates = (original coordinate - translation) * zoom
  // have to start ids at 1, because 0 is falsy lol
  nodes: {
    1: { id: 1, x: 0, y: 0, icon: "L" },
    2: { id: 2, x: 32, y: 32, icon: "I" },
    3: { id: 3, x: 64, y: 64, icon: "M" },
    4: { id: 4, x: 96, y: 96, icon: "f" },
    5: { id: 5, x: 96, y: 129, icon: "O" },
  },
  zoom: 1,
  translation: { x: 0, y: 0 }, // this is pre-zoom
  setZoom: (zoom) => set({ zoom }),
  setTranslation: (translate) =>
    set({ translation: { x: translate.x, y: translate.y } }),
  addNode: (node) => {
    const nextId = Math.max(0, ...Object.keys(useStore.getState().nodes)) + 1;
    return set((state) => ({
      nodes: {
        ...state.nodes,
        [nextId]: {
          ...node,
          id: nextId,
          x:
            (node.x - 16 * (state.zoom - 1)) / state.zoom + state.translation.x,
          y:
            (node.y - 16 * (state.zoom - 1)) / state.zoom + state.translation.y,
        },
      },
    }));
  },
  updateNode: (node) =>
    set((state) => ({
      nodes: {
        ...state.nodes,
        [node.id]: node,
      },
    })),
  removeNode: (nodeId) =>
    set((state) => {
      const newNodes = { ...state.nodes };
      delete newNodes[nodeId];
      return { nodes: newNodes };
    }),
}));

export const Canvas = () => {
  const canvas = useRef();
  const trash = useRef();
  const nodes = useStore((s) => s.nodes);
  const [resize, setResize] = useState(0); // dummy state to force re-render on resize
  const updateNode = useStore((s) => s.updateNode);
  const removeNode = useStore((s) => s.removeNode);
  const translation = useStore((s) => s.translation);
  const setTranslation = useStore((s) => s.setTranslation);
  const zoom = useStore((s) => s.zoom);
  const setZoom = useStore((s) => s.setZoom);
  const [showTrash, setShowTrash] = useState(false);
  const [shiftDown, setShiftDown] = useState(false);
  const { darkMode } = useDarkMode();
  const { collapse } = useOverlayCollapse();
  const newNode = useNewNodeStore((s) => s.newNode);
  const [mouseDown, setMouseDown] = useState({
    down: false, // true when mouse is down, otherwise false
    last_time: null, // populated with the last time we moused down
    on_node: null, // will be a node id if we're over a node
  });

  const handleMouseDown = (e) => {
    console.log("mouse down");
    collapse();

    if (canvas.current !== null) {
      const rect = canvas.current.getBoundingClientRect();
      const mouseX = e.clientX - rect.left;
      const mouseY = e.clientY - rect.top;
      const edgeLength = 32 * zoom;

      for (const node of Object.values(nodes)) {
        const nodeX = (node.x - translation.x) * zoom;
        const nodeY = (node.y - translation.y) * zoom;
        if (
          mouseX >= nodeX
          && mouseX <= nodeX + edgeLength
          && mouseY >= nodeY
          && mouseY <= nodeY + edgeLength
        ) {
          console.log("mouse down on node:", node.id);
          setMouseDown({
            down: true,
            last_time: e.timeStamp,
            on_node: node.id,
          });
          return;
        }
      }
    }

    setMouseDown({
      down: true,
      last_time: e.timeStamp,
      on_node: null,
    });
  };

  const handleMouseUp = (e) => {
    console.log("mouse up");

    if (showTrash && mouseDown.on_node && trash.current) {
      const rect = trash.current.getBoundingClientRect();
      const center = {
        x: (rect.left + rect.right) / 2,
        y: (rect.top + rect.bottom) / 2,
      };
      const distance = Math.hypot(center.x - e.clientX, center.y - e.clientY);
      if (distance <= 100) {
        console.log("deleting node:", mouseDown.on_node);
        removeNode(mouseDown.on_node);
      }
    }
    setShowTrash(false);
    setMouseDown({
      ...mouseDown,
      down: false,
      on_node: null,
    });
  };

  useEffect(() => {
    if (newNode !== null) {
      setShowTrash(true);
    } else if (newNode === null) {
      setShowTrash(false);
    }
  }, [newNode]);

  const handleWheel = (e) => {
    e.preventDefault();

    let newZoom = zoom + e.deltaY * -0.01;
    newZoom = Math.min(Math.max(0.5, newZoom), 8);

    const rect = canvas.current.getBoundingClientRect();
    const mouseX = e.clientX - rect.left;
    const mouseY = e.clientY - rect.top;
    const newTranslationX = translation.x + mouseX / zoom - mouseX / newZoom;
    const newTranslationY = translation.y + mouseY / zoom - mouseY / newZoom;

    setTranslation({ x: newTranslationX, y: newTranslationY });
    setZoom(newZoom);
  };

  const handleMouseMove = (e) => {
    if (mouseDown.down && !mouseDown.on_node) {
      const newTranslation = {
        x: translation.x - e.movementX / zoom,
        y: translation.y - e.movementY / zoom,
      };
      setTranslation(newTranslation);
    } else if (mouseDown.down && mouseDown.on_node) {
      // move the node
      const node = nodes[mouseDown.on_node];
      const newX = node.x + e.movementX / zoom;
      const newY = node.y + e.movementY / zoom;
      updateNode({ ...node, x: newX, y: newY });
      setShowTrash(true);
    }
  };

  const handleMouseOut = (e) => {
    // don't trash anything
    if (newNode === null) {
      setShowTrash(false);
    }
    setMouseDown({
      ...mouseDown,
      down: false,
    });
  };

  useEffect(() => {
    if (!canvas.current) return;

    const handleResize = () => {
      if (!canvas.current) return;
      canvas.current.width = window.innerWidth;
      canvas.current.height = window.innerHeight - 1;
      setResize(Math.random());
    };

    const handleKeyDown = (e) => {
      if (e.key === "Shift") {
        console.log("shift keydown");
        setShiftDown(true);
      }
    };

    const handleKeyUp = (e) => {
      if (e.key === "Shift") {
        console.log("shift keyup");
        setShiftDown(false);
      }
    };

    handleResize();
    window.addEventListener("resize", handleResize);
    window.addEventListener("keydown", handleKeyDown);
    window.addEventListener("keyup", handleKeyUp);
    return () => {
      window.removeEventListener("resize", handleResize);
      window.removeEventListener("keydown", handleKeyDown);
      window.removeEventListener("keyup", handleKeyUp);
    };
  }, [canvas.current]);

  useEffect(() => {
    const ctx = canvas.current.getContext("2d");

    // TODO: figure out all the nodes that are currently visible
    // const edgeLength = zoom * 32;
    // const translationX = translation.x * zoom;
    // const translationY = translation.y * zoom;
    // for node of nodes
    // const nodeX = node.x * zoom;
    // const nodeY = node.y * zoom;
    // if (nodeX + edgeLength > translationX || nodeX < translationX + width) && (nodeY + edgeLength > translationY || nodeY < translationY + height)
    // then keep the node
    // otherwise, discard

    ctx.clearRect(0, 0, canvas.current.width, canvas.current.height);

    const edgeLength = 32 * zoom;
    const translationX = translation.x * zoom;
    const translationY = translation.y * zoom;
    for (const node of Object.values(nodes)) {
      const nodeX = node.x * zoom;
      const nodeY = node.y * zoom;
      ctx.fillStyle = darkMode ? WHITE : DARK_BLUE;
      ctx.fillRect(
        nodeX - translationX,
        nodeY - translationY,
        edgeLength,
        edgeLength,
      );

      ctx.fillStyle = darkMode ? DARK_BLUE : WHITE;
      ctx.font = `${edgeLength}px Arial, Helvetica, Verdana, Geneva, sans-serif`;
      ctx.fillText(
        node.icon,
        nodeX - translationX,
        nodeY - translationY + edgeLength,
      );
    }
  }, [canvas.current, resize, showTrash, darkMode, translation, zoom, nodes]);

  return (
    <div className="flex min-h-screen w-full items-start justify-end bg-stone-50 dark:bg-sky-950">
      <canvas
        ref={canvas}
        onMouseDown={handleMouseDown}
        onMouseUp={handleMouseUp}
        onMouseMove={handleMouseMove}
        onWheel={handleWheel}
        onMouseOut={handleMouseOut}
        width={300}
        height={1200}
      />
      <div
        ref={trash}
        className={
          "pointer-events-none absolute bg-rose-600 dark:bg-red-600"
          + (showTrash ? " opacity-100" : " opacity-0")
        }
        style={{
          bottom: "-100px",
          right: "-100px",
          width: "200px",
          height: "200px",
          borderRadius: "50%",
          transition: "opacity 0.5s",
        }}
      />
    </div>
  );
};
