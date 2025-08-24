import { Overlay } from "./overlay/Overlay";
import { Canvas } from "./canvas/Canvas";

export const App = () => {
  return (
    <div className="relative min-h-screen w-full text-stone-950 dark:text-stone-50">
      <Overlay />
      <Canvas />
    </div>
  );
};
