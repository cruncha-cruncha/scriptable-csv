import { create } from "zustand";

export const useStore = create((set) => ({
  // these are in "node coordinates"
  // canvas coordinates = (node coordinate - translation) * zoom
  // and likewise node coordinates = (canvas coordinates / zoom) + translation
  // have to start ids at 1, because 0 is falsy lol
  nodes: {},
  canvasCursor: {
    is_down: false, // true or false
    up_at: null, // null, or timestamp of this last mouse up
    on_node: null, // null or node_id
    on_port: null, // null or { node_id, port_num }
    on_empty: null, // null, true, or false
  },
  visible: {
    nodes: [],
    links: [],
  },
  showTrash: false,
  zoom: 1, // roughly [0.5, 8], 0.5 = nodes appear smaller, 8 = nodes appear larger
  translation: { x: 0, y: 0 }, // this is pre-zoom
  setCanvasCursor: (canvasCursor) => set({ canvasCursor }),
}));
