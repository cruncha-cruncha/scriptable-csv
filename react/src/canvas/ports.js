import { useStore } from "./CanvasStore";

export const EDGE_OFFSET = 5;

// link = { start: { nodeId, portNum }, end: { nodeId, portNum } }
// returns a unique identifier for the link
// will return the same id if start and end are swapped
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
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "TOP_LEFT",
          content: "data",
          connection: "aggregator",
          multiShot: false,
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "C":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "RIGHT_MIDDLE",
          content: "data",
          connection: "oneshot",
          multiShot: false,
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "D":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "RIGHT_MIDDLE",
          content: "data",
          connection: "oneshot",
          multiShot: false,
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "E":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "RIGHT_MIDDLE",
          content: "data",
          connection: "oneshot",
          multiShot: false,
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "F":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "LEFT_MIDDLE",
          content: "data",
          connection: "aggregator",
          multiShot: false,
        },
        2: {
          num: 2,
          slot: "BOTTOM_LEFT",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
        3: {
          num: 3,
          slot: "BOTTOM_RIGHT",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "f":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "code",
          connection: "aggregator",
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "BOTTOM_MIDDLE",
          content: "code",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "I":
      return {
        0: {
          num: 0,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "L":
      return {
        0: {
          num: 0,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "M":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "RIGHT_MIDDLE",
          content: "data",
          connection: "oneshot",
          multiShot: false,
        },
        2: {
          num: 2,
          slot: "LEFT_MIDDLE",
          content: "code",
          connection: "aggregator",
          multiShot: false,
        },
        3: {
          num: 3,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "N":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "O":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "aggregator",
          multiShot: false,
        },
      };
    case "S":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "LEFT_MIDDLE",
          content: "code",
          connection: "aggregator",
          multiShot: false,
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "X":
      return {
        0: {
          num: 0,
          slot: "TOP_LEFT",
          content: "data",
          connection: "terminus",
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "TOP_RIGHT",
          content: "data",
          connection: "terminus",
          multiShot: false,
        },
        2: {
          num: 2,
          slot: "LEFT_MIDDLE",
          content: "code",
          connection: "aggregator",
          multiShot: false,
        },
        3: {
          num: 3,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    case "Y":
      return {
        0: {
          num: 0,
          slot: "TOP_MIDDLE",
          content: "data",
          connection: "terminus",
          multiShot: false,
        },
        1: {
          num: 1,
          slot: "LEFT_MIDDLE",
          content: "code",
          connection: "aggregator",
          multiShot: false,
        },
        2: {
          num: 2,
          slot: "BOTTOM_MIDDLE",
          content: "data",
          connection: "spawn",
          multiShot: false,
        },
      };
    default: 
      return {};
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
