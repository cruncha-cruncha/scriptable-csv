import { useState, useContext } from "react";
import { create } from "zustand";
import { RefContext } from "../App";
import init, { greet, quick_validate } from "../wasm/small_data.js";
import { useStore as useCanvasStore } from "../canvas/CanvasStore";
import { useStore as useFileStore } from "./FileTab.jsx";
import { updateVisible } from "../canvas/Canvas.jsx";
import { formatJson } from "./FileTab.jsx";
import { StyledButton } from "./FileTab.jsx";

export const useStore = create(() => ({
  validationErrors: [],
}));

export const centerNode = ({ refs, nodeId }) => {
  const nodes = useCanvasStore.getState().nodes;
  const node = nodes[nodeId];
  if (!node) {
    console.warn(`Node with id ${nodeId} does not exist.`);
    return;
  }

  const canvasRect = refs.canvasRef.current.getBoundingClientRect();
  const toolbarRect = refs.toolbarRef.current.getBoundingClientRect();
  const zoom = useCanvasStore.getState().zoom;
  const tY = node.y - canvasRect.height / 2 / zoom + 16;
  const tX = node.x - (toolbarRect.width + canvasRect.width) / 2 / zoom + 16;

  useCanvasStore.setState((s) => ({
    ...s,
    translation: {
      x: tX,
      y: tY,
    },
  }));

  updateVisible({ refs });
};

export const ErrorsTab = () => {
  const refs = useContext(RefContext);
  const [initialized, setInitialized] = useState(false);
  const validationErrors = useStore((s) => s.validationErrors);
  const labelById = useCanvasStore((s) => s.visible.labelById);

  const handleTest = async () => {
    const config = useFileStore.getState().config;
    const nodes = useCanvasStore.getState().nodes;
    const links = useCanvasStore.getState().links;
    const data = formatJson({ config, nodes, links });

    if (!initialized) {
      await init();
      setInitialized(true);
    }

    const validation_errors = quick_validate(
      {},
      data.links,
      data.nodes.map((n) => ({ [genusToEnum({ genus: n.info.genus })]: n })),
    );

    // every validation_error should be an object with: location, message
    // message is a string
    // location is one of the following objects:
    // - Graph: { }
    // - Node: { node_id: u32 }
    // - Port: { node_id: u32, port_num: u32 }
    // - Link: { start: { node_id: u32, port_num: u32 }, end: { node_id: u32, port_num: u32 } }

    const newValidationErrors = [];

    for (const err of validation_errors) {
      if (err.location.Graph) {
        newValidationErrors.push({
          tag: "graph",
          message: err.message,
          buttons: [],
        });
      } else if (err.location.Node) {
        newValidationErrors.push({
          tag: "node",
          message: err.message,
          location: `(at node id ${err.location.Node.node_id})`,
          buttons: [
            {
              text: "node",
              onClick: () => {
                centerNode({ refs, nodeId: err.location.Node.node_id });
              },
            },
          ],
        });
      } else if (err.location.Port) {
        newValidationErrors.push({
          tag: "port",
          message: err.message,
          location: `(at port ${err.location.Port.port_num}, on node ${err.location.Port.node_id})`,
          buttons: [
            {
              text: "node",
              onClick: () => {
                centerNode({ refs, nodeId: err.location.Port.node_id });
              },
            },
          ],
        });
      } else if (err.location.Link) {
        newValidationErrors.push({
          tag: "link",
          message: err.message,
          location: `(at link starting from node ${err.location.Link.start.node_id}, port ${err.location.Link.start.port_num} and ending at node ${err.location.Link.end.node_id}, port ${err.location.Link.end.port_num})`,
          buttons: [
            {
              text: "start node",
              onClick: () => {
                centerNode({ refs, nodeId: err.location.Link.start.node_id });
              },
            },
            {
              text: "end node",
              onClick: () => {
                centerNode({ refs, nodeId: err.location.Link.end.node_id });
              },
            },
          ],
        });
      }
    }

    useStore.setState({ validationErrors: newValidationErrors });
  };

  const toggleNodeIds = () => {
    useCanvasStore.setState((s) => ({
      visible: { ...s.visible, labelById: !s.visible.labelById },
    }));
  };

  return (
    <div className="m-2 mt-0">
      <div className="flex flex-col gap-2">
        <StyledButton onClick={handleTest} className="!text-left">
          test
        </StyledButton>
        <StyledButton onClick={toggleNodeIds} className="!text-left">
          {labelById ? "label nodes by type" : "label nodes by ID"}
        </StyledButton>
      </div>
      <ul>
        {validationErrors.map((err, index) => (
          <li key={index} className="my-4">
            <p>{err.message} {err.location}</p>
            {err.buttons.map((btn, btnIndex) => (
              <button
                key={btnIndex}
                onClick={btn.onClick}
                className="mr-4 cursor-pointer">
                [{btn.text}]
              </button>
            ))}
          </li>
        ))}
      </ul>
    </div>
  );
};

export const genusEnumMap = () => ({
  row_append: "RowAppend",
  column_clone: "ColumnClone",
  column_reorder: "ColumnReorder",
  column_rename: "ColumnRename",
  row_filter: "RowFilter",
  input_function: "InputFunction",
  input_file: "InputFile",
  input_literal: "InputLiteral",
  row_merge: "RowMerge",
  column_number: "ColumnNumber",
  output_directory: "OutputDirectory",
  row_sort: "RowSort",
  special_cross_product: "SpecialCrossProduct",
  column_synthesize: "ColumnSynthesize",
});

export const genusToEnum = ({ genus }) => {
  return genusEnumMap()[genus];
};
