import { create } from "zustand";
import { useStore as useCanvasStore } from "../canvas/CanvasStore";

export const useStore = create(() => ({
  fileName: "csv-spec.json",
}));

export const FileTab = () => {
  const fileName = useStore((state) => state.fileName);

  const StyledButton = ({ children, className, ...props }) => (
    <button
      className={`mx-2 cursor-pointer rounded-md bg-sky-950 p-2 text-right text-stone-50 hover:bg-sky-700 dark:bg-blue-50 dark:text-stone-950 dark:hover:bg-blue-300 ${className}`}
      {...props}>
      {children}
    </button>
  );

  const handleOpen = () => {
    console.log("Open file dialog");
  };

  const handleNew = () => {
    window.open(window.location.href, "_blank").focus();
  };

  const handleDownload = () => {
    console.log("Download file dialog");
    const nodes = useCanvasStore.getState().nodes;
    const links = useCanvasStore.getState().links;
    const data = formatJson({ nodes, links });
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

  return (
    <div className="flex flex-col gap-2">
      <input
        type="text"
        className="m-2 px-1"
        value={fileName}
        onChange={(e) => useStore.setState({ fileName: e.target.value })}
      />
      <StyledButton onClick={handleOpen}>Open</StyledButton>
      <StyledButton onClick={handleNew}>New</StyledButton>
      <StyledButton onClick={handleDownload}>Download</StyledButton>
    </div>
  );
};

// nodes = the full nodes object
// links = the full links object
export const formatJson = ({ nodes, links }) => {
  const config = {};

  const outputNodes = [];
  for (const node of Object.values(nodes || {})) {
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

  const outputLinks = Object.values(links || []).map((link) => {
    let start = {
      node_id: link.start.nodeId,
      port_num: link.start.portNum,
    };
    let end = {
      node_id: link.end.nodeId,
      port_num: link.end.portNum,
    };

    const start_node = nodes[link.start.nodeId];
    if (start_node.ports[link.start.portNum]?.connection !== "spawn") {
      [start, end] = [end, start];
    }

    const portInfo = start_node.ports[link.start.portNum];
    const content = {
      data_type: portInfo?.content,
      multi_shot: portInfo?.multiShot,
    };

    return {
      content,
      start,
      end,
    };
  });

  return {
    config,
    nodes: outputNodes,
    links: outputLinks,
  };
};

const kindToGenus = ({ kind }) => {
  switch (kind) {
    case "A":
      return "row_append";
    case "C":
      return "column_clone";
    case "D":
      return "row_reorder";
    case "E":
      return "column_rename";
    case "F":
      return "row_filter";
    case "f":
      return "input_function";
    case "I":
      return "input_file";
    case "L":
      return "input_literal";
    case "M":
      return "row_merge";
    case "N":
      return "column_number";
    case "O":
      return "output_directory";
    case "S":
      return "row_sort";
    case "X":
      return "special_cross_product";
    case "Y":
      return "column_synthesize";
  }
};
