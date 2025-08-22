import { create } from "zustand";

import "./App.css";

const useStore = create((set) => ({
  count: 0,
  increment: () => set((state) => ({ count: state.count + 1 })),
}));

function App() {
  const { count, increment } = useStore();

  return (
    <div className="bg-stone-50">
      <h1 className="text-3xl font-bold"> Hello world! </h1>
      <button onClick={increment}>count is {count}</button>
    </div>
  );
}

export default App;
