import { useContext, useEffect } from "react";
import { create } from "zustand";
import { useStore as useCanvasStore } from "../canvas/CanvasStore";
import { getNodeInfo, renderPortsInfo } from "./NodesTab";
import { RefContext } from "../App";
import { updateVisible } from "../canvas/Canvas";
import { linkId } from "../canvas/ports";
import { propagateMultiShot } from "../canvas/multi_shot";
import { centerNode } from "./ErrorsTab";
import { StyledButton } from "./FileTab";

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
  const hasNodes = useCanvasStore(
    (s) => s.nodes && Object.keys(s.nodes).length > 0,
  );
  const visibleLinks = useCanvasStore((s) => s.visible.links);
  const labelById = useCanvasStore((s) => s.visible.labelById);
  const refs = useContext(RefContext);

  const genericInfo = getNodeInfo({ kind: node?.kind });

  useEffect(() => {
    console.log("highlighting code");
    // TODO: make this more selective
    window.Prism?.highlightAll();
  }, [node]);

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
          <div key={detail.name} className="mb-3 flex flex-col">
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
          <div key={detail.name} className="mb-3 flex flex-col">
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
        // https://gomakethings.com/how-to-add-syntax-highlighting-to-code-as-a-user-types-in-realtime-with-vanilla-javascript/
        element = (
          <div key={detail.name} className="mb-3 flex flex-col">
            <label htmlFor={detail.name}>{detail.title}</label>
            <div className="code-editor grid grid-cols-1 grid-rows-1 gap-0 font-mono">
              <pre className="col-start-1 col-end-2 row-start-1 row-end-2 !m-0 !rounded-none !border !border-sky-950 !bg-stone-50 !px-2 !py-1 !shadow-none dark:!border-stone-50 dark:!bg-sky-950">
                <code className="language-python">{detail.value}</code>
              </pre>
              <textarea
                className="col-start-1 col-end-2 row-start-1 row-end-2 border bg-transparent px-2 py-1 text-transparent caret-stone-950 dark:caret-stone-50"
                id={detail.name}
                value={detail.value}
                rows={4}
                spellCheck="false"
                autoCorrect="off"
                autoCapitalize="off"
                translate="no"
                onChange={(e) => {
                  updateValue({
                    nodeId,
                    detailName: detail.name,
                    newValue: e.target.value,
                  });
                }}
              />
            </div>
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

  const toggleNodeIds = () => {
    useCanvasStore.setState((s) => ({
      visible: { ...s.visible, labelById: !s.visible.labelById },
    }));
  };

  const emptyMessage =
    !hasNodes ?
      "Add a node onto the canvas, then double click it to view details."
    : "Double click on a node to view details.";

  return (
    <div className="m-2 mt-0">
      <div className="flex flex-col gap-2">
        <StyledButton
          onClick={() => centerNode({ refs, nodeId: node?.id })}
          className="!text-left"
          disabled={!node}>
          center this node
        </StyledButton>
        <StyledButton onClick={toggleNodeIds} className="!text-left">
          {labelById ? "label nodes by type" : "label nodes by ID"}
        </StyledButton>
      </div>
      <div className="mt-2">
        {(!node && <p>{emptyMessage}</p>) || (
          <>
            <p className="mb-2">
              Node #{node?.id}, type {node?.kind} ({genericInfo?.name})
            </p>
            <div className="mb-2">{fields}</div>
            <div className="mb-2">{renderPortsInfo({ kind: node?.kind })}</div>
            <div className="mb-2">
              <p>Links:</p>
              {links.length === 0 && <p className="px-2 opacity-50">none</p>}
              <div>
                {links.map((link) => (
                  <button
                    onMouseEnter={() => highlightLink(link)}
                    onMouseLeave={() => unhighlightLink(link)}
                    onClick={() => deleteLink(link)}
                    key={linkId(link)}
                    className="flex w-full cursor-pointer justify-between rounded px-2 hover:bg-rose-600 dark:hover:bg-red-600">
                    <span>
                      {link.start.nodeId}:{link.start.portNum} {"-"}{" "}
                      {link.end.nodeId}:{link.end.portNum}
                    </span>
                  </button>
                ))}
              </div>
            </div>
          </>
        )}
      </div>
    </div>
  );
};
