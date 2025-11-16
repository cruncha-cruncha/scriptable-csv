import { create } from "zustand";

export const useStore = create(() => ({
  // these are in "node coordinates"
  // canvas coordinates = (node coordinate - translation) * zoom
  // and likewise node coordinates = (canvas coordinates / zoom) + translation
  nodes: {}, // [id]: { id, kind, x, y, details: { <anything> }, ports: { [num]: { num, slot, content, connection, multiShot }}}
  canvasCursor: {
    is_down: false, // true or false
    up_at: null, // null, or timestamp of this last mouse up
    on_node: null, // null or node_id
    on_port: null, // null or { node_id, port_num }
    on_empty: null, // null, true, or false
  },
  visible: {
    labelById: false, // if true, show node ids, else show node kinds
    nodes: [], // same as node values above
    links: [], // { start: { nodeId, portNum }, end: { nodeId, portNum } }
  },
  showTrash: false,
  zoom: 1, // roughly [0.5, 8], 0.5 = nodes appear smaller, 8 = nodes appear larger
  translation: { x: 0, y: 0 }, // this is pre-zoom
  newLink: null, // null or { start: ( x, y, nodeId, portNum ), end: ( x, y ) }
  // 'start' and 'end' have no meaning in terms of the eventual logic in the exported csv, they're just names
  // in here, it's safe to assume that start.nodeId <= end.nodeId
  links: {}, // key = linkId (see linkId function in ports.js), value = { start: { nodeId, portNum }, end: { nodeId, portNum } }
  highlight: {
    nodes: [], // node ids
    links: [], // link ids
  },
}));
