// TODO: how to click-drag onto canvas?

export const QuickNodes = () => {
  const handleMouseDown = (nodeType) => {
    console.log("mouse down on node type:", nodeType);
  }

  return (
    <div className="flex flex-col gap-2">
      <button onMouseDown={() => handleMouseDown("A")}>A</button>
      <button>C</button>
      <button>D</button>
      <button>E</button>
      <button>F</button>
      <button>f</button>
      <button>I</button>
      <button>L</button>
      <button>M</button>
      <button>N</button>
      <button>O</button>
      <button>S</button>
      <button>X</button>
      <button>Y</button>
    </div>
  );
};
