import { create } from "zustand";

export const useStore = create((set) => ({
  // these are the "original coordinates"
  // canvas coordinates = (original coordinate - translation) * zoom
  // have to start ids at 1, because 0 is falsy lol
  nodes: {
    1: { id: 1, x: 0, y: 0, kind: "L" },
    2: { id: 2, x: 32, y: 32, kind: "I" },
    3: { id: 3, x: 64, y: 64, kind: "M" },
    4: { id: 4, x: 96, y: 96, kind: "f" },
    5: { id: 5, x: 96, y: 129, kind: "O" },
  },
  canvasCursor: {
    is_down: false,
    up_at: null,
    on_node: null,
    on_port: null,
    on_empty: null,
    with_shift: null,
  },
  showTrash: false,
  zoom: 1,
  translation: { x: 0, y: 0 }, // this is pre-zoom
  setZoom: (zoom) => set({ zoom }),
  setTranslation: (translate) =>
    set({ translation: { x: translate.x, y: translate.y } }),
  // assume dx and dy are in pixels
  translate: ({ dx, dy }) =>
    set((state) => {
      return {
        translation: {
          x: state.translation.x - dx / state.zoom,
          y: state.translation.y - dy / state.zoom,
        },
      };
    }),
  // assumes x and y are pixel coordinates on screen
  addNode: ({ x, y, kind }) => {
    // this assumes that node.x and node.y are in canvas coordinates
    // it also keeps the center the same: adjusts for translation and zoom
    const nextId = Math.max(0, ...Object.keys(useStore.getState().nodes)) + 1;
    return set((state) => ({
      nodes: {
        ...state.nodes,
        [nextId]: {
          id: nextId,
          kind,
          x: (x - 16 * (state.zoom - 1)) / state.zoom + state.translation.x,
          y: (y - 16 * (state.zoom - 1)) / state.zoom + state.translation.y,
        },
      },
    }));
  },
  moveNode: ({ id, dx, dy }) =>
    set((state) => {
      const node = state.nodes[id];
      if (!node) return;
      const newNode = {
        ...node,
        x: node.x + dx / state.zoom,
        y: node.y + dy / state.zoom,
      };
      return {
        nodes: {
          ...state.nodes,
          [id]: newNode,
        },
      };
    }),
  removeNode: (nodeId) =>
    set((state) => {
      const newNodes = { ...state.nodes };
      delete newNodes[nodeId];
      return { nodes: newNodes };
    }),
  setCanvasCursor: (canvasCursor) => set({ canvasCursor }),
  setShowTrash: (showTrash) => set({ showTrash }),
}));
