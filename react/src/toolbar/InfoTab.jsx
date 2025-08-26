import { useDarkMode } from "./useDarkMode";

export const InfoTab = () => {
  const { darkMode, toggleDarkMode } = useDarkMode();

  return (
    <div className="m-2 mt-0">
      <p>
        Navigation: pan around the canvas by clicking on empty space then
        dragging. Zoom by scrolling.
      </p>
      <p>
        Here's some info, like a link to my{" "}
        <a href="https://github.com/cruncha-cruncha/">github</a>
      </p>
      <p>
        and maybe a link to the compiled rust executable for actually running
        the config we build
      </p>
      <p>
        Scriptable csv is a tool for building a csv transformation pipeline.
        This GUI is just to build the config json. When it comes times to
        actually run the pipeline, you need to download it, then run an
        executable
      </p>
      <button className="cursor-pointer" onClick={toggleDarkMode}>
        {darkMode ? "Toggle Light Mode" : "Toggle Dark Mode"}
      </button>
    </div>
  );
};
