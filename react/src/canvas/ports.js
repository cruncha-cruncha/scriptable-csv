import { useStore } from "./CanvasStore";

export const EDGE_OFFSET = 5;

export const linkId = (link) => {
  if (link.start.nodeId === link.end.nodeId) {
    const nodeId = link.start.nodeId;
    if (link.start.portNum <= link.end.portNum) {
      return `${nodeId}:${link.start.portNum}-${nodeId}:${link.end.portNum}`;
    } else {
      return `${nodeId}:${link.end.portNum}-${nodeId}:${link.start.portNum}`;
    }
  } else if (link.start.nodeId < link.end.nodeId) {
    return `${link.start.nodeId}:${link.start.portNum}-${link.end.nodeId}:${link.end.portNum}`;
  } else {
    return `${link.end.nodeId}:${link.end.portNum}-${link.start.nodeId}:${link.start.portNum}`;
  }
};

// calculate port position
export const calculatePortPosition = ({ slot, x, y }) => {
  switch (slot) {
    case "TOP_MIDDLE":
      return {
        x: x + 16,
        y: y - EDGE_OFFSET,
      };
    case "TOP_LEFT":
      return {
        x: x + 8,
        y: y - EDGE_OFFSET,
      };
    case "TOP_RIGHT":
      return {
        x: x + 24,
        y: y - EDGE_OFFSET,
      };
    case "RIGHT_MIDDLE":
      return {
        x: x + 32 + EDGE_OFFSET,
        y: y + 16,
      };
    case "RIGHT_TOP":
      return {
        x: x + 32 + EDGE_OFFSET,
        y: y + 8,
      };
    case "RIGHT_BOTTOM":
      return {
        x: x + 32 + EDGE_OFFSET,
        y: y + 24,
      };
    case "BOTTOM_MIDDLE":
      return {
        x: x + 16,
        y: y + 32 + EDGE_OFFSET,
      };
    case "BOTTOM_RIGHT":
      return {
        x: x + 24,
        y: y + 32 + EDGE_OFFSET,
      };
    case "BOTTOM_LEFT":
      return {
        x: x + 8,
        y: y + 32 + EDGE_OFFSET,
      };
    case "LEFT_MIDDLE":
      return {
        x: x - EDGE_OFFSET,
        y: y + 16,
      };
    case "LEFT_TOP":
      return {
        x: x - EDGE_OFFSET,
        y: y + 8,
      };
    case "LEFT_BOTTOM":
      return {
        x: x - EDGE_OFFSET,
        y: y + 24,
      };
  }
};

export const makePortsForNode = ({ kind }) => {
  switch (kind) {
    case "A":
      return {
        0: {
          num: 0,
          slot: "TOP_RIGHT",
          content: "data",
          connection: "terminus",
        },
        1: {
          num: 1,
          slot: "TOP_LEFT",
          content: "data",
          connection: "aggregator",
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
    case "C":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
        },
        1: {
          num: 1,
          slot: "RIGHT_MIDDLE",
          content: "data",
          connection: "oneshot",
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
    case "D":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
        },
        1: {
          num: 1,
          slot: "RIGHT_MIDDLE",
          content: "data",
          connection: "oneshot",
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
    case "E":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
        },
        1: {
          num: 1,
          slot: "RIGHT_MIDDLE",
          content: "data",
          connection: "oneshot",
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
    case "F":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
        },
        1: {
          num: 1,
          slot: "LEFT_MIDDLE",
          content: "data",
          connection: "aggregator",
        },
        2: {
          num: 2,
          slot: "BOTTOM_LEFT",
          content: "data",
          connection: "spawn",
        },
        3: {
          num: 3,
          slot: "BOTTOM_RIGHT",
          content: "data",
          connection: "spawn",
        },
      };
    case "f":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "code",
          connection: "aggregator",
        },
        1: {
          num: 1,
          slot: "BOTTOM_MIDDLE",
          content: "code",
          connection: "spawn",
        },
      };
    case "I":
      return {
        0: {
          num: 0,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
    case "L":
      return {
        0: {
          num: 0,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
    case "M":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
        },
        1: {
          num: 1,
          slot: "RIGHT_MIDDLE",
          content: "data",
          connection: "oneshot",
        },
        2: {
          num: 2,
          slot: "LEFT_MIDDLE",
          content: "code",
          connection: "aggregator",
        },
        3: {
          num: 3,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
    case "N":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
        },
        1: {
          num: 1,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
    case "O":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "aggregator",
        },
      };
    case "S":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
        },
        1: {
          num: 1,
          slot: "LEFT_MIDDLE",
          content: "code",
          connection: "aggregator",
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
    case "X":
      return {
        0: {
          num: 0,
          slot: "TOP_LEFT",
          content: "data",
          connection: "terminus",
        },
        1: {
          num: 1,
          slot: "TOP_RIGHT",
          content: "data",
          connection: "terminus",
        },
        2: {
          num: 2,
          slot: "LEFT_MIDDLE",
          content: "code",
          connection: "aggregator",
        },
        3: {
          num: 3,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
    case "Y":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
        },
        1: {
          num: 1,
          slot: "LEFT_MIDDLE",
          content: "code",
          connection: "aggregator",
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
        },
      };
  }
};

export const getPortSide = ({ slot }) => {
  return slot.split("_")[0];
};

export const getControlPoint = ({ nodeId, portNum }) => {
  const offset = 50;

  const node = useStore.getState().nodes[nodeId];
  const port = node.ports[portNum];
  const { x, y } = calculatePortPosition({
    slot: port.slot,
    x: node.x,
    y: node.y,
  });

  const side = getPortSide({ slot: port.slot });
  switch (side) {
    case "TOP":
      return { x, y: y - offset };
    case "BOTTOM":
      return { x, y: y + offset };
    case "LEFT":
      return { x: x - offset, y };
    case "RIGHT":
      return { x: x + offset, y };
  }
};
