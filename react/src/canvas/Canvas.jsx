import { useEffect, useState, useContext } from "react";
import { RefContext } from "../App";
import { useDarkMode } from "../toolbar/useDarkMode";
import { useToolbarCollapse } from "../toolbar/Toolbar";
import { useStore as useNewNodeStore } from "../toolbar/QuickNodes";
import { useStore } from "./CanvasStore";
import { calculatePortPosition } from "./ports";

export const WHITE = "oklch(98.5% 0.001 106.423)";
export const DARK_BLUE = "oklch(29.3% 0.066 243.157)";
export const BLACK = "oklch(14.7% 0.004 49.25)";

export const Canvas = () => {
  const { toolbarRef, trashRef, canvasRef } = useContext(RefContext);

  const { darkMode } = useDarkMode();

  const zoom = useStore((s) => s.zoom);
  const translation = useStore((s) => s.translation);
  const nodes = useStore((s) => s.nodes);

  const setZoom = useStore((s) => s.setZoom);
  const setTranslation = useStore((s) => s.setTranslation);
  const showTrash = useStore((s) => s.showTrash);
  const setShowTrash = useStore((s) => s.setShowTrash);
  const [shiftDown, setShiftDown] = useState(false);

  const { collapse: collapseToolbar } = useToolbarCollapse();
  const newNode = useNewNodeStore((s) => s.newNode);
  const [resize, setResize] = useState(0); // dummy state to force re-render on resize
  const canvasCursor = useStore((s) => s.canvasCursor);
  const setCanvasCursor = useStore((s) => s.setCanvasCursor);

  const handleMouseDown = (e) => {
    console.log("mouse down");
    if (!canvasRef.current) return;

    // add class pointer-events-none to toolbar
    if (toolbarRef.current) {
      toolbarRef.current.classList.add("pointer-events-none");
    }

    // set down_at, on_node, on_port, on_empty, and with_shift
    // const down_at = e.timeStamp;

    // figure out if we're on node
    let on_node = null;
    const rect = canvasRef.current.getBoundingClientRect();
    const mouseX = (e.clientX - rect.left) / zoom + translation.x;
    const mouseY = (e.clientY - rect.top) / zoom + translation.y;
    for (const node of Object.values(nodes)) {
      if (
        mouseX >= node.x
        && mouseX <= node.x + 32
        && mouseY >= node.y
        && mouseY <= node.y + 32
      ) {
        console.log("mouse down on node:", node.id);
        on_node = node.id;
        break;
      }
    }

    // TODO: calculate on_port
    let on_port = null;
    for (const node of Object.values(nodes)) {
      for (const port of Object.values(node.ports)) {
        const { x, y } = calculatePortPosition({
          slot: port.slot,
          x: node.x,
          y: node.y,
        });
        const distance = Math.hypot(x - mouseX, y - mouseY);
        if (distance <= 4) {
          on_port = { nodeId: node.id, portId: port.id };
          console.log("on port!", on_port);
        }
      }
    }

    // calculate on_empty
    const on_empty = !on_node && !on_port;

    // with_shift
    const with_shift = shiftDown;

    // if on_node, then show trash
    if (on_node) {
      setShowTrash(true);
    }

    if (on_empty) {
      // collapse toolbar
      collapseToolbar();
    }

    // update info
    setCanvasCursor({
      ...canvasCursor,
      is_down: true,
      on_node,
      on_port,
      on_empty,
      with_shift,
    });
  };

  const handleWheel = (e) => {
    e.preventDefault();

    let newZoom = zoom + e.deltaY * -0.01;
    newZoom = Math.min(Math.max(0.5, newZoom), 8);

    const rect = canvasRef.current.getBoundingClientRect();
    const mouseX = e.clientX - rect.left;
    const mouseY = e.clientY - rect.top;
    const newTranslationX = translation.x + mouseX / zoom - mouseX / newZoom;
    const newTranslationY = translation.y + mouseY / zoom - mouseY / newZoom;

    setTranslation({ x: newTranslationX, y: newTranslationY });
    setZoom(newZoom);
  };

  useEffect(() => {
    if (!canvasRef.current) return;

    const handleResize = () => {
      if (!canvasRef.current) return;
      canvasRef.current.width = window.innerWidth;
      canvasRef.current.height = window.innerHeight - 1;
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
  }, [canvasRef.current]);

  useEffect(() => {
    if (!canvasRef.current) return;
    const ctx = canvasRef.current.getContext("2d");

    ctx.clearRect(0, 0, canvasRef.current.width, canvasRef.current.height);

    const edgeLength = 32 * zoom;
    const viewboxLeft = translation.x * zoom;
    const viewboxTop = translation.y * zoom;
    for (const node of Object.values(nodes)) {
      const nodeX = node.x * zoom;
      const nodeY = node.y * zoom;

      // this is meant to skip nodes that aren't in the "viewbox", but is it necessary? performant?
      if (
        (nodeX + edgeLength < viewboxLeft
          || nodeX > viewboxLeft + canvasRef.current.width)
        && (nodeY + edgeLength < viewboxTop
          || nodeY > viewboxTop + canvasRef.current.height)
      ) {
        continue;
      }

      ctx.fillStyle = darkMode ? WHITE : DARK_BLUE;
      ctx.fillRect(
        nodeX - viewboxLeft,
        nodeY - viewboxTop,
        edgeLength,
        edgeLength,
      );

      ctx.fillStyle = darkMode ? DARK_BLUE : WHITE;
      ctx.font = `${edgeLength}px Arial, Helvetica, Verdana, Geneva, sans-serif`;
      ctx.fillText(
        node.kind,
        nodeX - viewboxLeft,
        nodeY - viewboxTop + edgeLength,
      );

      for (const port of Object.values(node.ports)) {
        const { x, y } = calculatePortPosition({
          slot: port.slot,
          x: node.x,
          y: node.y,
        });
        ctx.fillStyle = darkMode ? WHITE : DARK_BLUE;
        ctx.beginPath();
        ctx.arc(
          x * zoom - viewboxLeft,
          y * zoom - viewboxTop,
          2 * zoom,
          0,
          2 * Math.PI,
        );
        ctx.fill();
      }
    }
  }, [
    canvasRef.current,
    resize,
    showTrash,
    darkMode,
    translation,
    zoom,
    nodes,
  ]);

  return (
    <div className="flex min-h-screen w-full items-start justify-end bg-stone-50 dark:bg-sky-950">
      <canvas
        ref={canvasRef}
        onMouseDown={handleMouseDown}
        onWheel={handleWheel}
        width={300}
        height={1200}
      />
      <div
        ref={trashRef}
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
