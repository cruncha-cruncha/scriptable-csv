import { useEffect, useState, useContext } from "react";
import { RefContext, withinTrashZone } from "../App";
import { useDarkMode } from "../toolbar/useDarkMode";
import { toolbarCollapseHelper } from "../toolbar/Toolbar";
import { useStore } from "./CanvasStore";
import { calculatePortPosition } from "./ports";

export const WHITE = "oklch(98.5% 0.001 106.423)";
export const DARK_BLUE = "oklch(29.3% 0.066 243.157)";
export const BLACK = "oklch(14.7% 0.004 49.25)";

const updateVisible = (refs) => {
  const { canvasRef } = refs;

  useStore.setState((s) => {
    const viewBox = {
      top: s.translation.y,
      left: s.translation.x,
      bottom: s.translation.y + canvasRef.current.clientHeight / s.zoom,
      right: s.translation.x + canvasRef.current.clientWidth / s.zoom,
    };

    let visibleNodes = [];
    for (const node of Object.values(useStore.getState().nodes)) {
      const inViewBox = !(
        node.x + 32 < viewBox.left
        || node.x > viewBox.right
        || node.y + 32 < viewBox.top
        || node.y > viewBox.bottom
      );
      if (inViewBox) {
        visibleNodes.push(node);
      }
    }

    return {
      visible: {
        ...s.visible,
        nodes: visibleNodes,
      },
    };
  });
};

const handleMouseDown = (e, refs) => {
  console.log("mouse down");
  const { canvasRef } = refs;
  if (!canvasRef.current) return;

  // we can only click on visible nodes
  const visibleNodes = useStore.getState().visible.nodes;

  // convert mouseX and mouseY into node coordinates
  const rect = canvasRef.current.getBoundingClientRect();
  const zoom = useStore.getState().zoom;
  const translation = useStore.getState().translation;
  const mouseX = (e.clientX - rect.left) / zoom + translation.x;
  const mouseY = (e.clientY - rect.top) / zoom + translation.y;

  // figure out if we're on node
  let on_node = null;
  for (const node of visibleNodes) {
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

  // figure out if we're on a port
  let on_port = null;
  if (!on_port) {
    nodeLoop: for (const node of visibleNodes) {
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
          break nodeLoop;
        }
      }
    }
  } else {
    on_port = false;
  }

  // calculate on_empty
  const on_empty = !on_node && !on_port;

  // update canvasCursor
  useStore.setState((s) => ({
    canvasCursor: {
      ...s.canvasCursor,
      is_down: true,
      on_node,
      on_port,
      on_empty,
    },
  }));

  // if on_node, then show trash
  if (on_node) {
    useStore.setState({ showTrash: true });
  }

  if (on_empty) {
    toolbarCollapseHelper().collapse();
  }
};

export const handleMouseMove = (e, refs) => {
  // if not is_down, do nothing and exit early
  const canvasCursor = useStore.getState().canvasCursor;
  if (!canvasCursor.is_down) return;

  // if on_node, move the node
  if (canvasCursor.on_node) {
    useStore.setState((s) => {
      const node = s.nodes[canvasCursor.on_node];
      const newNode = {
        ...node,
        x: node.x + e.movementX / s.zoom,
        y: node.y + e.movementY / s.zoom,
      };
      return {
        nodes: {
          ...s.nodes,
          [node.id]: newNode,
        },
        visible: {
          ...s.visible,
          nodes: s.visible.nodes.map((n) => (n.id === node.id ? newNode : n)),
        },
      };
    });
  }

  // if on_port, update the newLink
  if (canvasCursor.on_port) {
    // TODO
  }

  // if on_empty, move the canvas (translation)
  if (canvasCursor.on_empty) {
    useStore.setState((s) => ({
      translation: {
        x: s.translation.x - e.movementX / s.zoom,
        y: s.translation.y - e.movementY / s.zoom,
      },
    }));
    updateVisible(refs);
  }
};

export const handleMouseUp = (e, refs) => {
  const canvasCursor = useStore.getState().canvasCursor;
  if (!canvasCursor.is_down) return;

  // always hide trash
  useStore.setState({ showTrash: false });

  if (canvasCursor.on_node) {
    if (withinTrashZone({ x: e.clientX, y: e.clientY, ...refs })) {
      console.log("deleting node:", canvasCursor.on_node);
      useStore.setState((s) => {
        {
          const newNodes = { ...s.nodes };
          delete newNodes[canvasCursor.on_node];
          return { nodes: newNodes };
        }
      });
      // TODO: remove links
      updateVisible(refs);
    }
  }

  if (canvasCursor.on_port) {
    // TODO: if over another port, draw it
  }

  // always update canvasCursor
  useStore.setState((s) => ({
    canvasCursor: {
      ...s.canvasCursor,
      up_at: Date.now(),
      is_down: false,
    },
  }));
};

export const handleMouseOut = () => {
  useStore.setState((s) => ({
    canvasCursor: {
      ...s.canvasCursor,
      is_down: false,
    },
    showTrash: false,
  }));
};

export const handleWheel = (e, refs) => {
  e.preventDefault();

  useStore.setState((s) => {
    let newZoom = s.zoom + e.deltaY * -0.01;
    newZoom = Math.min(Math.max(0.5, newZoom), 8);

    const rect = refs.canvasRef.current.getBoundingClientRect();
    const mouseX = e.clientX - rect.left;
    const mouseY = e.clientY - rect.top;
    const newTranslationX =
      s.translation.x + mouseX / s.zoom - mouseX / newZoom;
    const newTranslationY =
      s.translation.y + mouseY / s.zoom - mouseY / newZoom;

    return {
      zoom: newZoom,
      translation: { x: newTranslationX, y: newTranslationY },
    };
  });

  updateVisible(refs);
};

export const Canvas = () => {
  const refs = useContext(RefContext);
  const { darkMode } = useDarkMode();
  const visible = useStore((s) => s.visible);
  const showTrash = useStore((s) => s.showTrash);
  const [resize, setResize] = useState(0); // dummy state to force re-render on resize

  useEffect(() => {
    if (!refs.canvasRef.current) return;

    const handleResize = () => {
      if (!refs.canvasRef.current) return;
      refs.canvasRef.current.width = window.innerWidth;
      refs.canvasRef.current.height = window.innerHeight - 1;
      setResize(Math.random());
    };

    const handleKeyDown = (e) => {
      if (e.key === "Shift") {
        console.log("shift keydown");
      }
    };

    const handleKeyUp = (e) => {
      if (e.key === "Shift") {
        console.log("shift keyup");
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
  }, [refs.canvasRef.current]);

  useEffect(() => {
    if (!refs.canvasRef.current) return;
    const ctx = refs.canvasRef.current.getContext("2d");

    ctx.clearRect(
      0,
      0,
      refs.canvasRef.current.width,
      refs.canvasRef.current.height,
    );

    const zoom = useStore.getState().zoom;
    const translation = useStore.getState().translation;

    const edgeLength = 32 * zoom;

    for (const node of visible.nodes) {
      const nodeX = (node.x - translation.x) * zoom;
      const nodeY = (node.y - translation.y) * zoom;

      ctx.fillStyle = darkMode ? WHITE : DARK_BLUE;
      ctx.fillRect(nodeX, nodeY, edgeLength, edgeLength);

      ctx.fillStyle = darkMode ? DARK_BLUE : WHITE;
      ctx.font = `${edgeLength}px Arial, Helvetica, Verdana, Geneva, sans-serif`;
      ctx.fillText(node.kind, nodeX, nodeY + edgeLength);

      for (const port of Object.values(node.ports)) {
        const { x, y } = calculatePortPosition({
          slot: port.slot,
          x: node.x,
          y: node.y,
        });
        ctx.fillStyle = darkMode ? WHITE : DARK_BLUE;
        ctx.beginPath();
        ctx.arc(
          (x - translation.x) * zoom,
          (y - translation.y) * zoom,
          2 * zoom,
          0,
          2 * Math.PI,
        );
        ctx.fill();
      }
    }
  }, [refs.canvasRef.current, resize, darkMode, visible]);

  return (
    <div className="flex min-h-screen w-full items-start justify-end bg-stone-50 dark:bg-sky-950">
      <canvas
        ref={refs.canvasRef}
        onMouseDown={(e) => handleMouseDown(e, refs)}
        onWheel={(e) => handleWheel(e, refs)}
        width={300}
        height={1200}
      />
      <div
        ref={refs.trashRef}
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
