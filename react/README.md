# React

Technologies:

- Node 22
- pnpm
- vanilla JS
- React
- Zustand
- ~~FabricJS~~ no, rethink this
- Tailwind

## Nodes

Each node is a square. Top: input, right: oneshot, left: code, bottom: output. Row append has a special triangular input port to specify that it’s an aggregator. Key is top, right, bottom, left

So two types of port: round or triangular. Three types of side: 0 port, 1 port, or 2 port. Three types of link: single, multi, and code.

- A - row Append: 2,0,1,1, and the top-left port is triangular because it’s the aggregator
- C - column Clone: 1,1,1,0
- D - column reorDer: 1,1,1,0
- E - column rEname: 1,1,1,0
- F - row Filter: 1,0,1,1
- I - Input files: 0,0,1,0
- L - input Literal: 0,0,1,0
- M - row Merge: 1,1,1,1
- N - column Number: 1,0,1,0
- O - Output directory: 1,0,0,0
- S - row Sort: 1,0,1,1
- X - special cross product: 2,0,1,1, the top-right port is file_1 and top-left is file_2
- Y - column sYnth: 1,0,1,1
- weird f - input Function: 1,0,1,0, and the top port should be triangular because it’s an aggregator

## UI

- pane on the left side, canvas where nodes live on the right. Pane is collapsible
- pane has five tabs:
  - information: question mark icon, link to open examples, link to github, tutorials, documentation? Link to download the rust script on it's own. Also! [Day / night mode](https://tailwindcss.com/docs/dark-mode)
  - file actions: open, new, save, save as. On new, must provide a name for the file as well as a root path.
  - nodes
  - node detail: this pane will open when you double click on a node in the canvas, and allow you to edit all it's details. Would be nice if you could test Lua code in here too
  - run debug: when clicking run, the debug info shows up in here. Not applicable for the web-only version
- the canvas has some controls overlaid in the top left:
  - the root path and name of the file. This is not a control, just information. On the desktop version, this can be moved to the top bar.
  - zoom level slider. Can also zoom using some modifier + scroll wheel? but not everyone has a control wheel.
  - Undo action button
  - download button. to download the script. Is the same as save, but will put it right in your downloads folder.
  - Redo action button
- the canvas should be infinite. Zoom should be kept to sane levels
- other actions on the canvas:
  - right-click on a link or node to delete it
  - click and drag from any node port to create a link
  - click and drag on empty space to select multiple nodes
    - can copy-paste them, even in-between canvases. How? idk
