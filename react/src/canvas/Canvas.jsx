import { useEffect, useState, useContext } from "react";
import { RefContext } from "../App";
import { useDarkMode } from "../toolbar/useDarkMode";
import { useToolbarCollapse } from "../toolbar/Toolbar";
import { useStore as useNewNodeStore } from "../toolbar/QuickNodes";
import { useStore } from "./CanvasStore";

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
        on_node = node.id;
        break;
      }
    }

    // TODO: calculate on_port
    const on_port = null;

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
    const translationX = translation.x * zoom;
    const translationY = translation.y * zoom;
    for (const node of Object.values(nodes)) {
      const nodeX = node.x * zoom;
      const nodeY = node.y * zoom;

      // this is meant to skip nodes that aren't in the "viewbox", but is it necessary? performant?
      if (
        (nodeX + edgeLength < translationX
          || nodeX > translationX + canvasRef.current.width)
        && (nodeY + edgeLength < translationY
          || nodeY > translationY + canvasRef.current.height)
      ) {
        continue;
      }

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
        node.kind,
        nodeX - translationX,
        nodeY - translationY + edgeLength,
      );
    }
  }, [canvasRef.current, resize, showTrash, darkMode, translation, zoom, nodes]);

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
