import { useEffect, useContext } from "react";
import { RefContext, withinTrashZone, useExampleStore } from "../App";
import { useDarkMode } from "../toolbar/useDarkMode";
import {
  toolbarCollapseHelper,
  useStore as useToolbarStore,
} from "../toolbar/Toolbar";
import { parseLinks, parseNodes } from "../toolbar/FileTab";
import { useStore as useDetailStore } from "../toolbar/DetailTab";
import { useStore } from "./CanvasStore";
import { calculatePortPosition, getControlPoint, linkId } from "./ports";
import { propagateMultiShot } from "./multi_shot";

export const WHITE = "oklch(98.5% 0.001 106.423)";
export const DARK_ROSE = "oklch(58.6% 0.253 17.585)";
export const DARK_RED = "oklch(57.7% 0.245 27.325)";
export const DARK_BLUE = "oklch(29.3% 0.066 243.157)";
export const BLACK = "oklch(14.7% 0.004 49.25)";

export const updateVisible = ({ refs }) => {
  const { canvasRef } = refs;

  useStore.setState((s) => {
    const viewBox = {
      top: s.translation.y,
      left: s.translation.x,
      bottom: s.translation.y + canvasRef.current.clientHeight / s.zoom,
      right: s.translation.x + canvasRef.current.clientWidth / s.zoom,
    };

    let visibleNodes = [];
    for (const node of Object.values(s.nodes)) {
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
    // we want the most recently added nodes to be on top
    visibleNodes.sort((a, b) => a.id - b.id);

    let visibleLinks = [];
    let alreadySeen = new Set();
    for (const link of Object.values(s.links)) {
      for (const node of visibleNodes) {
        const linkIdStr = linkId(link);
        if (
          (link.start.nodeId === node.id || link.end.nodeId === node.id)
          && !alreadySeen.has(linkIdStr)
        ) {
          visibleLinks.push(link);
          alreadySeen.add(linkIdStr);
        }
      }
    }

    return {
      visible: {
        ...s.visible,
        nodes: visibleNodes,
        links: visibleLinks,
      },
    };
  });
};

const handleMouseDown = ({ e, refs }) => {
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
  // we want to hit the visually top node first, so search in reverse
  for (let i = visibleNodes.length - 1; i >= 0; i--) {
    const node = visibleNodes[i];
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
  if (on_node === null) {
    nodeLoop: for (const node of visibleNodes) {
      for (const port of Object.values(node.ports)) {
        const { x, y } = calculatePortPosition({
          slot: port.slot,
          x: node.x,
          y: node.y,
        });
        const distance = Math.hypot(x - mouseX, y - mouseY);
        if (distance <= 4) {
          on_port = { nodeId: node.id, portNum: port.num };
          useStore.setState({
            newLink: {
              start: { x, y, nodeId: node.id, portNum: port.num },
              end: { x: mouseX, y: mouseY },
            },
          });
          break nodeLoop;
        }
      }
    }
  } else {
    on_port = false;
  }

  // calculate on_empty
  const on_empty = on_node === null && !on_port;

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
  if (on_node !== null) {
    useStore.setState({ showTrash: true });
  }

  // if (on_empty) {
  //   // TODO: only collapse toolbar onMouseUp if over empty and we haven't moved
  //   toolbarCollapseHelper().collapse();
  // }
};

export const handleMouseMove = ({ e, refs }) => {
  // if not is_down, do nothing and exit early
  const canvasCursor = useStore.getState().canvasCursor;
  if (!canvasCursor.is_down) return;

  // if on_node, move the node
  if (canvasCursor.on_node !== null) {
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
    const rect = refs.canvasRef.current.getBoundingClientRect();
    useStore.setState((s) => ({
      newLink: {
        ...s.newLink,
        end: {
          x: (e.clientX - rect.left) / s.zoom + s.translation.x,
          y: (e.clientY - rect.top) / s.zoom + s.translation.y,
        },
      },
    }));
  }

  // if on_empty, move the canvas (translation)
  if (canvasCursor.on_empty) {
    useStore.setState((s) => ({
      translation: {
        x: s.translation.x - e.movementX / s.zoom,
        y: s.translation.y - e.movementY / s.zoom,
      },
    }));
    updateVisible({ refs });
  }
};

export const handleMouseUp = ({ e, refs }) => {
  const canvasCursor = useStore.getState().canvasCursor;
  if (!canvasCursor.is_down) return;

  // always hide trash
  useStore.setState({ showTrash: false });

  if (canvasCursor.on_node !== null) {
    if (withinTrashZone({ x: e.clientX, y: e.clientY, ...refs })) {
      console.log("deleting node:", canvasCursor.on_node);
      // delete the node
      useStore.setState((s) => {
        const newNodes = { ...s.nodes };
        delete newNodes[canvasCursor.on_node];
        // delete all associated links
        const newLinks = { ...s.links };
        for (const link of Object.values(newLinks)) {
          if (
            link.start.nodeId === canvasCursor.on_node
            || link.end.nodeId === canvasCursor.on_node
          ) {
            delete newLinks[linkId(link)];
          }
        }
        return {
          nodes: newNodes,
          links: newLinks,
        };
      });
      propagateMultiShot();
      updateVisible({ refs });
    } else if (canvasCursor.up_at && Date.now() - canvasCursor.up_at < 300) {
      // show node details panel in toolbar
      toolbarCollapseHelper().expand();
      useToolbarStore.setState({
        activeTab: "detail",
      });
      useDetailStore.setState({
        nodeId: canvasCursor.on_node,
      });
    }
  }

  if (canvasCursor.on_port) {
    // if over another port, save the link
    const zoom = useStore.getState().zoom;
    const translation = useStore.getState().translation;
    const rect = refs.canvasRef.current.getBoundingClientRect();
    const mouseX = (e.clientX - rect.left) / zoom + translation.x;
    const mouseY = (e.clientY - rect.top) / zoom + translation.y;

    let linkEnd = null;
    nodeLoop: for (const node of useStore.getState().visible.nodes) {
      for (const port of Object.values(node.ports)) {
        const { x, y } = calculatePortPosition({
          slot: port.slot,
          x: node.x,
          y: node.y,
        });
        const distance = Math.hypot(x - mouseX, y - mouseY);
        if (distance <= 4) {
          linkEnd = { nodeId: node.id, portNum: port.num };
          break nodeLoop;
        }
      }
    }

    if (linkEnd) {
      const originalLink = useStore.getState().newLink;
      const newLink = {
        start: {
          nodeId: originalLink.start.nodeId,
          portNum: originalLink.start.portNum,
        },
        end: linkEnd,
      };
      if (newLink.start.nodeId > newLink.end.nodeId) {
        [newLink.start, newLink.end] = [newLink.end, newLink.start];
      }

      let sameNode = false;
      if (newLink.start.nodeId === newLink.end.nodeId) {
        sameNode = true;
      }

      // don't add if is a duplicate
      let isDuplicate = false;
      if (linkId(newLink) in useStore.getState().links) {
        isDuplicate = true;
      }

      // update state
      if (!isDuplicate && !sameNode) {
        useStore.setState((s) => ({
          links: { ...s.links, [linkId(newLink)]: newLink },
        }));
        propagateMultiShot();
        updateVisible({ refs });
      }
    }

    useStore.setState({ newLink: null });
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
    newLink: null,
    showTrash: false,
  }));
};

export const handleWheel = ({ e, refs }) => {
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

  updateVisible({ refs });
};

export const Canvas = () => {
  const refs = useContext(RefContext);
  const { darkMode } = useDarkMode();
  const visible = useStore((s) => s.visible);
  const highlight = useStore((s) => s.highlight);
  const newLink = useStore((s) => s.newLink);
  const showTrash = useStore((s) => s.showTrash);
  const exampleStatus = useExampleStore((s) => s.exampleStatus);
  const exampleData = useExampleStore((s) => s.exampleData);

  useEffect(() => {
    if (exampleStatus === "loaded" && exampleData) {
      console.log("resolving example data into canvas store:", exampleData);
        const links = parseLinks(exampleData);      
        const nodes = parseNodes(exampleData);      
        useStore.setState({ nodes, links });
        updateVisible({ refs });
    }
  }, [exampleStatus, exampleData]);

  useEffect(() => {
    if (!refs.canvasRef.current) return;

    const handleResize = () => {
      if (!refs.canvasRef.current) return;
      refs.canvasRef.current.width = window.innerWidth;
      refs.canvasRef.current.height = window.innerHeight - 1;
      updateVisible({ refs });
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

    console.log("drawing canvas");

    ctx.clearRect(
      0,
      0,
      refs.canvasRef.current.width,
      refs.canvasRef.current.height,
    );

    const zoom = useStore.getState().zoom;
    const translation = useStore.getState().translation;

    const edgeLength = 32 * zoom;

    // draw the nodes
    for (const node of visible.nodes) {
      const nodeX = (node.x - translation.x) * zoom;
      const nodeY = (node.y - translation.y) * zoom;

      ctx.fillStyle = darkMode ? WHITE : DARK_BLUE;
      ctx.fillRect(nodeX, nodeY, edgeLength, edgeLength);

      ctx.fillStyle = darkMode ? DARK_BLUE : WHITE;
      ctx.font = `${edgeLength}px Arial, Helvetica, Verdana, Geneva, sans-serif`;
      ctx.fillText(visible.labelById ? node.id : node.kind, nodeX, nodeY + edgeLength);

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

    if (newLink) {
      let start = {
        x: (newLink.start.x - translation.x) * zoom,
        y: (newLink.start.y - translation.y) * zoom,
      };

      let cp1 = getControlPoint({
        nodeId: newLink.start.nodeId,
        portNum: newLink.start.portNum,
      });
      cp1 = {
        x: (cp1.x - translation.x) * zoom,
        y: (cp1.y - translation.y) * zoom,
      };

      let end = {
        x: (newLink.end.x - translation.x) * zoom,
        y: (newLink.end.y - translation.y) * zoom,
      };

      let cp2 = end;

      ctx.lineWidth = 2 * zoom;
      ctx.strokeStyle = darkMode ? WHITE : DARK_BLUE;
      ctx.beginPath();
      ctx.moveTo(start.x, start.y);
      ctx.bezierCurveTo(cp1.x, cp1.y, cp2.x, cp2.y, end.x, end.y);
      ctx.stroke();
    }

    for (const link of visible.links) {
      const startNode = useStore.getState().nodes[link.start.nodeId];
      const startPort = startNode.ports[link.start.portNum];
      const endNode = useStore.getState().nodes[link.end.nodeId];
      const endPort = endNode.ports[link.end.portNum];
      const multiShot = startPort?.multiShot && endPort?.multiShot;

      let start = calculatePortPosition({
        slot: startPort.slot,
        x: startNode.x,
        y: startNode.y,
      });
      start = {
        x: (start.x - translation.x) * zoom,
        y: (start.y - translation.y) * zoom,
      };

      let cp1 = getControlPoint({
        nodeId: startNode.id,
        portNum: startPort.num,
      });
      cp1 = {
        x: (cp1.x - translation.x) * zoom,
        y: (cp1.y - translation.y) * zoom,
      };

      let end = calculatePortPosition({
        slot: endPort.slot,
        x: endNode.x,
        y: endNode.y,
      });
      end = {
        x: (end.x - translation.x) * zoom,
        y: (end.y - translation.y) * zoom,
      };

      let cp2 = getControlPoint({
        nodeId: endNode.id,
        portNum: endPort.num,
      });
      cp2 = {
        x: (cp2.x - translation.x) * zoom,
        y: (cp2.y - translation.y) * zoom,
      };

      const highLightLink = highlight.links.includes(linkId(link));
      const strokeColor = (() => {
        if (darkMode && highLightLink) return DARK_RED;
        if (darkMode && !highLightLink) return WHITE;
        if (!darkMode && highLightLink) return DARK_ROSE;
        if (!darkMode && !highLightLink) return DARK_BLUE;
      })();
      const bgColor = (() => {
        if (darkMode) return BLACK;
        if (!darkMode) return WHITE;
      })();

      if (multiShot) {
        ctx.lineWidth = 2 * zoom * 2;
        ctx.strokeStyle = strokeColor;
        ctx.beginPath();
        ctx.moveTo(start.x, start.y);
        ctx.bezierCurveTo(cp1.x, cp1.y, cp2.x, cp2.y, end.x, end.y);
        ctx.stroke();

        ctx.lineWidth = 2 * zoom * 0.6;
        ctx.strokeStyle = bgColor;
        ctx.beginPath();
        ctx.moveTo(start.x, start.y);
        ctx.bezierCurveTo(cp1.x, cp1.y, cp2.x, cp2.y, end.x, end.y);
        ctx.stroke();
      } else {
        ctx.lineWidth = 2 * zoom;
        ctx.strokeStyle = strokeColor;
        ctx.beginPath();
        ctx.moveTo(start.x, start.y);
        ctx.bezierCurveTo(cp1.x, cp1.y, cp2.x, cp2.y, end.x, end.y);
        ctx.stroke();
      }
    }
  }, [refs.canvasRef.current, darkMode, visible, newLink, highlight]);

  return (
    <div className="flex min-h-screen w-full items-start justify-end bg-stone-50 dark:bg-sky-950">
      <canvas
        ref={refs.canvasRef}
        onMouseDown={(e) => handleMouseDown({ e, refs })}
        onWheel={(e) => handleWheel({ e, refs })}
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
