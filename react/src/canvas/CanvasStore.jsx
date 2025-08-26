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
  zoom: 1,
  translation: { x: 0, y: 0 }, // this is pre-zoom
  setZoom: (zoom) => set({ zoom }),
  setTranslation: (translate) =>
    set({ translation: { x: translate.x, y: translate.y } }),
  addCanvasNode: ({ x, y, kind }) => {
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
  moveNode: ({ id, x, y }) =>
    set((state) => {
      if (!state.nodes[id]) return;
      return {
        nodes: {
          ...state.nodes,
          [id]: {
            ...state.nodes[id],
            x,
            y,
          },
        },
      };
    }),
  removeNode: (nodeId) =>
    set((state) => {
      const newNodes = { ...state.nodes };
      delete newNodes[nodeId];
      return { nodes: newNodes };
    }),
}));
