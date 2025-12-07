import { useRef, useContext, useEffect } from "react";
import { create } from "zustand";
import { RefContext, useExampleStore } from "../App";
import { useStore as useCanvasStore } from "../canvas/CanvasStore";
import { linkId, makePortsForNode } from "../canvas/ports";
import { makeDefaultDetails } from "../canvas/details";
import { updateVisible } from "../canvas/Canvas";
import { useDarkMode } from "./useDarkMode";

export const useStore = create(() => ({
  fileName: "csv-spec.json",
  config: {
    description: "",
  },
}));

export const StyledButton = ({ children, className, ...props }) => (
  <button
    className={
      `rounded-md bg-sky-950 p-2 text-right text-stone-50 dark:bg-blue-50 dark:text-stone-950 ${className}`
      + (!props.disabled ?
        " cursor-pointer hover:bg-sky-700 dark:hover:bg-blue-300"
      : " cursor-not-allowed opacity-50")
    }
    {...props}>
    {children}
  </button>
);

export const FileTab = () => {
  const refs = useContext(RefContext);
  const fileName = useStore((state) => state.fileName);
  const hasNodes = useCanvasStore(
    (s) => s.nodes && Object.keys(s.nodes).length > 0,
  );
  const description = useStore((state) => state.config.description);
  const { darkMode, toggleDarkMode } = useDarkMode();
  const fileInputRef = useRef(null);
  const exampleStatus = useExampleStore((s) => s.exampleStatus);
  const exampleData = useExampleStore((s) => s.exampleData);
  const exampleName = useExampleStore((s) => s.exampleName);
  const addOrOpen = useRef(null); // null | "open" | "add"

  useEffect(() => {
    if (exampleStatus === "loaded" && exampleData) {
      console.log("resolving example data into FileTab store:", exampleData);
      const config = parseConfig(exampleData);
      console.log("parsed", { config });
      useStore.setState({ config, fileName: exampleName });
    }
  }, [exampleStatus, exampleName, exampleData]);

  const handleNew = () => {
    window.open("/", "_blank").focus();
  };

  const handleDownload = () => {
    console.log("Download file dialog");
    const config = useStore.getState().config;
    const nodes = useCanvasStore.getState().nodes;
    const links = useCanvasStore.getState().links;
    const data = formatJson({ config, nodes, links });
    const fileData = JSON.stringify(data, null, 2);
    const blob = new Blob([fileData], { type: "text/plain" });
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    // TODO: make sure the file has a json extension??
    link.download = fileName || "csv-spec.json";
    link.href = url;
    link.click();
    link.remove();
  };

  const handleAlign = () => {
    // put the top node in the top left of the canvas, by adjusting translation
    const nodes = useCanvasStore.getState().nodes;
    if (Object.keys(nodes).length <= 0) {
      alert("Canvas is empty");
      return;
    }

    let topNode = {};
    Object.values(nodes).forEach((node) => {
      if (
        !topNode.y
        || node.y <= topNode.y
        || (node.y === topNode.y && node.x < topNode.x)
      ) {
        topNode = { ...node };
      }
    });

    const { toolbarRef } = refs;
    const rect = toolbarRef.current.getBoundingClientRect();
    const zoom = useCanvasStore.getState().zoom;
    const newTranslation = {
      x: topNode.x - rect.width / zoom,
      y: topNode.y,
    };

    useCanvasStore.setState({ translation: newTranslation });
    updateVisible({ refs });
  };

  const handleOpen = () => {
    addOrOpen.current = "open";
    fileInputRef.current?.click();
  };

  const handleAdd = () => {
    addOrOpen.current = "add";
    fileInputRef.current?.click();
  };

  return (
    <div className="mx-2 flex flex-col gap-2">
      <div className="flex flex-col">
        <label htmlFor="fileName">Name:</label>
        <input
          id="fileName"
          type="text"
          className="flex-grow rounded border px-2 py-1"
          value={fileName}
          onChange={(e) => useStore.setState({ fileName: e.target.value })}
        />
        <input
          ref={fileInputRef}
          type="file"
          className="hidden"
          onChange={(e) => {
            if (e.target.files && e.target.files.length > 0) {
              const file = e.target.files[0];
              parseFile({ file })
                .then(({ config, nodes, links }) => {
                  if (addOrOpen.current === "open") {
                    useStore.setState({ config, fileName: file.name });
                    useCanvasStore.setState({ nodes, links });
                  } else if (addOrOpen.current === "add") {
                    avoidCollisionsWithExisting({ nodes, links, refs });
                    useCanvasStore.setState((s) => ({
                      nodes: { ...s.nodes, ...nodes },
                      links: { ...s.links, ...links },
                    }));
                  } else {
                    console.error("unhandled addOrOpen state");
                    return;
                  }
                  updateVisible({ refs });
                })
                .catch((err) => {
                  console.log("unable to parseFile", err);
                });
            }
          }}
        />
      </div>
      <div className="mb-1">
        <label htmlFor="description">Description:</label>
        <textarea
          type="text"
          className="w-full rounded border px-2 py-1"
          id="description"
          value={description}
          onChange={(e) =>
            useStore.setState((s) => ({
              ...s,
              config: { ...s.config, description: e.target.value },
            }))
          }
        />
      </div>
      <StyledButton onClick={toggleDarkMode} className="!text-left">
        {darkMode ? "toggle light mode" : "toggle dark mode"}
      </StyledButton>
      <StyledButton
        onClick={handleAlign}
        className="!text-left"
        disabled={!hasNodes}>
        find top left node
      </StyledButton>
      <StyledButton onClick={handleOpen}>Open</StyledButton>
      <StyledButton onClick={handleAdd}>Add</StyledButton>
      <StyledButton onClick={handleNew}>New</StyledButton>
      <StyledButton onClick={handleDownload}>Download</StyledButton>
      <div className="mt-1 mr-1">
        <p>
          Scriptable-CSV is a tool for building CSV transformation pipelines,
          runnable from the command line. Use this GUI to build a configuration
          JSON file, then execute the file using{" "}
          <a href="#" target="_blank" rel="noopener noreferrer">
            this binary
          </a>
          . For more information, visit{" "}
          <a
            href="https://github.com/cruncha-cruncha/"
            target="_blank"
            rel="noopener noreferrer">
            this projects repo on github
          </a>
          . Visit the 'Nodes' tab to get started, or click on one of the
          examples below:
        </p>
        <ul className="my-2">
          <li>
            <a
              target="_blank"
              rel="noopener noreferrer"
              href="/?example=big-nonsense">
              nonsense
            </a>
          </li>
          <li>
            <a
              target="_blank"
              rel="noopener noreferrer"
              href="/?example=combine-and-filter">
              combine all, find top
            </a>
          </li>
        </ul>
      </div>
    </div>
  );
};

// nodes = the full nodes object
// links = the full links object
export const formatJson = ({ config, nodes, links }) => {
  const outputConfig = { ...config };

  const outputNodes = [];
  const sortedNodes = Object.values(nodes || {}).sort((a, b) => a.id - b.id);
  for (const node of sortedNodes) {
    const details = Object.values(node.details || {}).reduce((acc, detail) => {
      return {
        ...acc,
        [detail.name]: detail.value,
      };
    }, {});

    outputNodes.push({
      info: {
        id: node.id,
        genus: kindToGenus({ kind: node.kind }),
        colour: "",
        x: node.x,
        y: node.y,
      },
      data: {
        ...details,
      },
    });
  }

  const sortedLinks = Object.values(links || {}).sort((a, b) => {
    linkId(a).localeCompare(linkId(b));
  });
  const outputLinks = sortedLinks.map((link) => {
    let start = {
      node_id: link.start.nodeId,
      port_num: link.start.portNum,
    };
    let end = {
      node_id: link.end.nodeId,
      port_num: link.end.portNum,
    };

    const start_node = nodes[link.start.nodeId];
    const end_node = nodes[link.end.nodeId];
    if (start_node.ports[link.start.portNum]?.connection !== "spawn") {
      [start, end] = [end, start];
    }

    const startPortInfo = start_node.ports[link.start.portNum];
    const endPortInfo = end_node.ports[link.end.portNum];
    const content = {
      data_type: startPortInfo.content, // if startPortInfo.content does not agree with endPortInfo.content then the configuration is invalid and the rust script will figure it out later, so just take the start arbitrarily
      multi_shot: startPortInfo.multiShot && endPortInfo.multiShot,
    };

    return {
      content,
      start,
      end,
    };
  });

  return {
    config: outputConfig,
    nodes: outputNodes,
    links: outputLinks,
  };
};

export const kindGenusMap = () => ({
  A: "row_append",
  C: "column_clone",
  D: "column_reorder",
  E: "column_rename",
  F: "row_filter",
  f: "input_function",
  I: "input_file",
  L: "input_literal",
  M: "row_merge",
  N: "column_number",
  O: "output_directory",
  S: "row_sort",
  X: "special_cross_product",
  Y: "column_synthesize",
});

export const kindToGenus = ({ kind }) => {
  return kindGenusMap()[kind];
};

export const genusToKind = ({ genus }) => {
  const map = kindGenusMap();
  return Object.keys(map).find((key) => map[key] === genus);
};

export const parseFile = async ({ file }) => {
  console.log("parsing file", file);

  const text = await file.text().catch((e) => {
    console.error("Error reading file", e);
    return null;
  });
  if (!text) return;

  let data = null;
  try {
    data = JSON.parse(text);
  } catch (e) {
    console.error("Error parsing JSON", e);
  }
  if (!data) return;

  console.log("data", data);

  const config = parseConfig(data);
  console.log("parsed", { config });

  const links = parseLinks(data);
  console.log("parsed", { links });

  const nodes = parseNodes(data);
  console.log("parsed", { nodes });

  return { config, nodes, links };
};

export const parseConfig = ({ config = {} }) => {
  return { description: config.description || "" };
};

export const avoidCollisionsWithExisting = ({ nodes, links, refs }) => {
  // prevent ID collisions
  const highestExistingId = Math.max(
    ...Object.keys(useCanvasStore.getState().nodes),
    -1,
  );
  let nextId = highestExistingId + 1;
  const idMap = {}; // oldId -> newId

  for (const node of Object.values(nodes)) {
    idMap[node.id] = nextId;
    node.id = nextId;
    nextId += 1;
  }

  for (const link of Object.values(links)) {
    link.start.nodeId = idMap[link.start.nodeId];
    link.end.nodeId = idMap[link.end.nodeId];
  }

  const updatedNodes = { ...nodes };
  Object.keys(updatedNodes).forEach((key) => delete nodes[key]);
  for (const node of Object.values(updatedNodes)) {
    nodes[node.id] = node;
  }

  const updatedLinks = { ...links };
  Object.keys(updatedLinks).forEach((key) => delete links[key]);
  for (const link of Object.values(updatedLinks)) {
    links[linkId(link)] = link;
  }

  // move nodes so top left is visible
  let topNode = {};
  Object.values(nodes).forEach((node) => {
    if (
      !topNode.y
      || node.y <= topNode.y
      || (node.y === topNode.y && node.x < topNode.x)
    ) {
      topNode = { ...node };
    }
  });

  const { toolbarRef } = refs;
  const rect = toolbarRef.current.getBoundingClientRect();
  const zoom = useCanvasStore.getState().zoom;
  const translation = useCanvasStore.getState().translation;
  const adjustment = {
    x: translation.x - (topNode.x - rect.width / zoom),
    y: translation.y - topNode.y,
  };

  for (const node of Object.values(nodes)) {
    node.x += adjustment.x;
    node.y += adjustment.y;
  }
};

export const parseLinks = ({ links = [] }) => {
  const parsedLinks = {};
  for (const link of links) {
    const { start, end } = link;
    if (!start || !end) continue;
    if (typeof start.node_id !== "number" || typeof end.node_id !== "number")
      continue;
    if (typeof start.port_num !== "number" || typeof end.port_num !== "number")
      continue;
    const newLink = {
      start: {
        nodeId: start.node_id,
        portNum: start.port_num,
      },
      end: {
        nodeId: end.node_id,
        portNum: end.port_num,
      },
    };
    parsedLinks[linkId(newLink)] = newLink;
  }
  return parsedLinks;
};

export const parseNodes = ({ nodes = [], links = [] }) => {
  const parsedNodes = {};
  for (const node of nodes) {
    const kind = genusToKind({ genus: node?.info?.genus });
    if (!kind) continue;

    const details = makeDefaultDetails({ kind });
    for (let [key, detail] of Object.entries(details)) {
      if (node?.data?.[key] === undefined) continue;
      details[key] = {
        ...detail,
        value: node.data[key],
      };
    }

    const ports = makePortsForNode({ kind });
    for (let [portNum, port] of Object.entries(ports)) {
      const someLink = links.find((link) => {
        return (
          (link?.start?.node_id === node?.info?.id
            && link?.start?.port_num === port.num)
          || (link?.end?.node_id === node?.info?.id
            && link?.end?.port_num === port.num)
        );
      });

      ports[portNum] = {
        ...port,
        multiShot: someLink?.content?.multi_shot || false,
      };
    }

    if (typeof node?.info?.id !== "number") continue;
    if (typeof node?.info?.x !== "number") continue;
    if (typeof node?.info?.y !== "number") continue;
    parsedNodes[node.info.id] = {
      id: node.info.id,
      kind,
      x: node.info.x,
      y: node.info.y,
      details,
      ports,
    };
  }

  return parsedNodes;
};
