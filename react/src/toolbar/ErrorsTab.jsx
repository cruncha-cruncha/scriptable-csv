// copy files from ....small-data/rust/pkg into ...small-data/react/src/wasm
import init, { greet } from "../wasm/small_data.js";

export const ErrorsTab = () => {
  const handleTest = () => {
    console.log('Test button clicked');
    init().then(() => {
      greet("WebAssembly");
    });
  }
  
  return (
    <div className="m-2 mt-0">
      <p>Errors</p>
      <button onClick={handleTest} className="cursor-pointer">test</button>
    </div>
  );
};