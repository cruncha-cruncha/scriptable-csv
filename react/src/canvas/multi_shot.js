import { useStore as useCanvasStore } from "./CanvasStore";

export const propagateMultiShot = () => {
  const links = useCanvasStore.getState().links;

  // set all links to be multi_shot: false
  const newNodes = {};
  for (const [nodeId, node] of Object.entries(
    useCanvasStore.getState().nodes,
  )) {
    const ports = {};
    for (const [portNum, port] of Object.entries(node.ports)) {
      ports[portNum] = { ...port, multiShot: false };
    }
    newNodes[nodeId] = { ...node, ports };
  }

  // find all input_file nodes
  const inputFileNodes = Object.values(newNodes).filter(
    (node) => node.kind === "I",
  );

  // starting from input_file nodes, start to propagate multiShot
  const to_propagate = []; // { nodeId, portNum }
  for (const inputFileNode of inputFileNodes) {
    if (inputFileNode.details.multi_shot.value) {
      // all spawn links from this node must be multi_shot
      const spawnPorts = [];
      for (const port of Object.values(inputFileNode.ports)) {
        if (port.connection === "spawn") {
          port.multiShot = true;
          spawnPorts.push({
            nodeId: inputFileNode.id,
            portNum: port.num, // uh oh this doesn't work?
          });
        }
      }

      // add the downstream nodes to be processed next
      for (const link of Object.values(links)) {
        if (
          spawnPorts.find(
            (p) =>
              p.nodeId === link.start.nodeId
              && p.portNum === link.start.portNum,
          )
        ) {
          to_propagate.push(link.end);
        } else if (
          spawnPorts.find(
            (p) =>
              p.nodeId === link.end.nodeId && p.portNum === link.end.portNum,
          )
        ) {
          to_propagate.push(link.start);
        }
      }
    }
  }

  // propagate all the way through
  const already_seen = new Set(); // nodeId
  while (to_propagate.length > 0) {
    const next = to_propagate.shift();
    if (already_seen.has(next.nodeId)) continue;
    already_seen.add(next.nodeId);

    // get the node
    const node = newNodes[next.nodeId];

    // set port at the link end to be multiShot
    const port = node.ports[next.portNum];
    if (port) {
      port.multiShot = true;
    }

    // skip multi_shot links going into the data aggregator port of a row_aggregator node: they will be squashed into one file
    if (node.kind === "A") {
      const port = node.ports[next.portNum];
      if (port?.content === "data" && port?.connection === "aggregator") {
        continue;
      }
    }

    // propagate multiShot
    const spawnPorts = [];
    for (const port of Object.values(node.ports)) {
      if (port.connection === "spawn") {
        port.multiShot = true;
        spawnPorts.push({
          nodeId: node.id,
          portNum: port.num,
        });
      }
    }

    // add the downstream nodes to be processed next
    for (const link of Object.values(links)) {
      if (
        spawnPorts.find(
          (p) =>
            p.nodeId === link.start.nodeId && p.portNum === link.start.portNum,
        )
      ) {
        to_propagate.push(link.end);
      } else if (
        spawnPorts.find(
          (p) => p.nodeId === link.end.nodeId && p.portNum === link.end.portNum,
        )
      ) {
        to_propagate.push(link.start);
      }
    }
  }

  // update state
  useCanvasStore.setState({ nodes: newNodes });

  // this function will NOT update visible nodes and links, that's up to the caller to handle
};
