import { useEffect, useState, useContext } from "react";
import { RefContext } from "../App";
import { useDarkMode } from "../overlay/useDarkMode";
import { useOverlayCollapse } from "../overlay/Overlay";
import { useStore as useNewNodeStore } from "../overlay/QuickNodes";
import { useStore } from "./CanvasStore";

export const WHITE = "oklch(98.5% 0.001 106.423)";
export const DARK_BLUE = "oklch(29.3% 0.066 243.157)";
export const BLACK = "oklch(14.7% 0.004 49.25)";

export const Canvas = () => {
  const { trashRef: trash, canvasRef: canvas } = useContext(RefContext);

  const { darkMode } = useDarkMode();

  const zoom = useStore((s) => s.zoom);
  const translation = useStore((s) => s.translation);
  const nodes = useStore((s) => s.nodes);

  const setZoom = useStore((s) => s.setZoom);
  const setTranslation = useStore((s) => s.setTranslation);
  const moveNode = useStore((s) => s.moveNode);
  const removeNode = useStore((s) => s.removeNode);
  
  const [showTrash, setShowTrash] = useState(false);
  const [shiftDown, setShiftDown] = useState(false);
  
  const { collapse } = useOverlayCollapse();
  const newNode = useNewNodeStore((s) => s.newNode);
  const [resize, setResize] = useState(0); // dummy state to force re-render on resize
  const [mouseDown, setMouseDown] = useState({
    down: false, // true when mouse is down, otherwise false
    last_time: null, // populated with the last time we moused down
    on_node: null, // will be a node id if we're over a node
  });

  const handleMouseDown = (e) => {
    console.log("mouse down");
    collapse();

    if (canvas?.current) {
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
    console.log("mouse up in canvas");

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
      moveNode({ id: mouseDown.on_node, x: newX, y: newY });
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
    if (!canvas?.current) return;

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
  }, [canvas?.current]);

  useEffect(() => {
    if (!canvas?.current) return;
    const ctx = canvas.current.getContext("2d");

    ctx.clearRect(0, 0, canvas.current.width, canvas.current.height);

    const edgeLength = 32 * zoom;
    const translationX = translation.x * zoom;
    const translationY = translation.y * zoom;
    for (const node of Object.values(nodes)) {
      const nodeX = node.x * zoom;
      const nodeY = node.y * zoom;

      // this is meant to skip nodes that aren't in the "viewbox", but is it necessary? performant?
      if (
        (nodeX + edgeLength < translationX
          || nodeX > translationX + canvas.current.width)
        && (nodeY + edgeLength < translationY
          || nodeY > translationY + canvas.current.height)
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
  }, [canvas?.current, resize, showTrash, darkMode, translation, zoom, nodes]);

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
