import { create } from "zustand";
import { useStore as useCanvasStore } from "../canvas/CanvasStore";

export const useStore = create(() => ({
  nodeId: null,
}));

const updateValue = ({ nodeId, detailName, newValue }) => {
  useCanvasStore.setState((s) => ({
    nodes: {
      ...s.nodes,
      [nodeId]: {
        ...s.nodes[nodeId],
        details: {
          ...s.nodes[nodeId].details,
          [detailName]: {
            ...s.nodes[nodeId].details[detailName],
            value: newValue,
          },
        },
      },
    },
  }));
};

export const DetailTab = () => {
  const nodeId = useStore((s) => s.nodeId);
  const node = useCanvasStore((s) => s.nodes[nodeId]);

  // console.log("node details", node?.details)

  let fields = [];
  for (const detail of Object.values(node?.details || {})) {
    // TODO: switch on detail.kind (boolean, string, filepath, or code)
    // somehow update details when the field updates
    let element;
    switch (detail.kind) {
      case "boolean":
        element = (
          <div key={detail.name} className="mb-2 flex gap-2">
            <input
              type="checkbox"
              id={detail.name}
              checked={detail.value}
              onChange={(e) => {
                updateValue({
                  nodeId,
                  detailName: detail.name,
                  newValue: e.target.checked,
                });
              }}
            />
            <label htmlFor={detail.name}>{detail.title}</label>
          </div>
        );
        break;
      case "string":
        element = (
          <div key={detail.name} className="mb-2 flex items-center gap-2">
            <label htmlFor={detail.name}>{detail.title}</label>
            <input
              type="text"
              className="rounded border p-1"
              id={detail.name}
              value={detail.value}
              onChange={(e) => {
                updateValue({
                  nodeId,
                  detailName: detail.name,
                  newValue: e.target.value,
                });
              }}
            />
          </div>
        );
        break;
      case "filepath":
        element = (
          <div key={detail.name} className="mb-2 flex items-center gap-2">
            <label htmlFor={detail.name}>{detail.title}</label>
            <input
              type="text"
              className="rounded border p-1"
              id={detail.name}
              value={detail.value}
              onChange={(e) => {
                updateValue({
                  nodeId,
                  detailName: detail.name,
                  newValue: e.target.value,
                });
              }}
            />
          </div>
        );
        break;
      case "code":
        element = (
          <div key={detail.name} className="mb-2 flex flex-col gap-1">
            <label htmlFor={detail.name}>{detail.title}</label>
            <textarea
              className="border p-1"
              id={detail.name}
              value={detail.value}
              onChange={(e) => {
                updateValue({
                  nodeId,
                  detailName: detail.name,
                  newValue: e.target.value,
                });
              }}
            />
          </div>
        );
        break;
    }

    fields.push(element);
  }

  return (
    <div className="m-2 mt-0">
      <p>Details</p>
      <p>node id: {node?.id}</p>
      <p>node kind: {node?.kind}</p>
      <div>{fields}</div>
    </div>
  );
};
