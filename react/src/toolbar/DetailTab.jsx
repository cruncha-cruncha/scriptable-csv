import { useContext } from "react";
import { create } from "zustand";
import { useStore as useCanvasStore } from "../canvas/CanvasStore";
import { getNodeInfo, renderPortsInfo } from "./NodesTab";
import { RefContext } from "../App";
import { updateVisible } from "../canvas/Canvas";
import { linkId } from "../canvas/ports";
import { propagateMultiShot } from "../canvas/multi_shot";
import { centerNode } from "./ErrorsTab";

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
  const visibleLinks = useCanvasStore((s) => s.visible.links);
  const refs = useContext(RefContext);

  const genericInfo = getNodeInfo({ kind: node?.kind });

  let fields = [];
  for (const detail of Object.values(node?.details || {})) {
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

                if (node.kind === "I" && detail.name === "multi_shot") {
                  propagateMultiShot();
                  updateVisible({ refs });
                }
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
              className="rounded border px-2 py-1"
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
              className="rounded border px-2 py-1"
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
              className="border px-2 py-1"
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

  let links = [];
  for (const link of visibleLinks) {
    if (link.start.nodeId === nodeId) {
      links.push(link);
    } else if (link.end.nodeId === nodeId) {
      links.push({
        start: link.end,
        end: link.start,
      });
    }
  }

  const highlightLink = (link) => {
    useCanvasStore.setState((s) => ({
      highlight: {
        ...s.highlight,
        links: [...s.highlight.links, linkId(link)],
      },
    }));
  };

  const unhighlightLink = (link) => {
    useCanvasStore.setState((s) => ({
      highlight: {
        ...s.highlight,
        links: s.highlight.links.filter((l) => l !== linkId(link)),
      },
    }));
  };

  const deleteLink = (link) => {
    unhighlightLink(link);
    useCanvasStore.setState((s) => {
      const newLinks = { ...s.links };
      delete newLinks[linkId(link)];
      return { links: newLinks };
    });
    propagateMultiShot();
    updateVisible({ refs });
  };

  return (
    <div className="m-2 mt-0">
      <p>Details</p>
      <p>node id: {node?.id}</p>
      <p>node kind: {node?.kind} - {genericInfo?.name}</p>
      <p>{genericInfo?.shortDesc}</p>
      <p className="cursor-pointer" onClick={() => centerNode({ refs, nodeId: node?.id })}>center</p>
      <div>{fields}</div>
      <div>{renderPortsInfo({ kind: node?.kind })}</div>
      <p>Links:</p>
      {links.length === 0 && <p>none</p>}
      <div>
        {links.map((link) => (
          <button
            onMouseEnter={() => highlightLink(link)}
            onMouseLeave={() => unhighlightLink(link)}
            onClick={() => deleteLink(link)}
            key={linkId(link)}
            className="flex w-full cursor-pointer justify-between rounded px-2 hover:bg-rose-600 dark:hover:bg-red-600">
            <span>
              {link.start.nodeId}:{link.start.portNum} {"-"} {link.end.nodeId}:
              {link.end.portNum}
            </span>
          </button>
        ))}
      </div>
    </div>
  );
};
