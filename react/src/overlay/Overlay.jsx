import { useContext } from "react";
import { create } from "zustand";
import { InfoTab } from "./InfoTab";
import { FileTab } from "./FileTab";
import { NodesTab } from "./NodesTab";
import { DetailTab } from "./DetailTab";
import { DebugTab } from "./DebugTab";
import { QuickNodes } from "./QuickNodes";
import { RefContext } from "../App";

const useStore = create((set) => ({
  overlayVisibility: "collapsed", // 'expanded' | 'collapsing' | 'collapsed' | 'expanding'
  activeTab: "info", // 'info' | 'file' | 'nodes' | 'detail' | 'debug'
  setOverlayVisibility: (visibility) =>
    set(() => ({ overlayVisibility: visibility })),
  setActiveTab: (tab) => set(() => ({ activeTab: tab })),
}));

export const useOverlayCollapse = () => {
  const overlayVisibility = useStore((s) => s.overlayVisibility);
  const setOverlayVisibility = useStore((s) => s.setOverlayVisibility);
  const transitionDuration = 200;

  const collapse = async () => {
    if (overlayVisibility === "expanded") {
      setOverlayVisibility("collapsing");
      await new Promise((resolve) => setTimeout(resolve, transitionDuration));
      setOverlayVisibility("collapsed");
    }
  };

  const expand = async () => {
    if (overlayVisibility === "collapsed") {
      setOverlayVisibility("expanding");
      await new Promise((resolve) => setTimeout(resolve, transitionDuration));
      setOverlayVisibility("expanded");
    }
  };

  return {
    overlayVisibility,
    collapse,
    expand,
  };
};

export const Overlay = () => {
  const { overlayVisibility, collapse, expand } = useOverlayCollapse();
  const activeTab = useStore((s) => s.activeTab);
  const setActiveTab = useStore((s) => s.setActiveTab);
  const { overlayRef } = useContext(RefContext);

  const handleToggle = async () => {
    if (overlayVisibility === "collapsed") {
      expand();
    } else {
      collapse();
    }
  };

  const ToggleButton = ({ left }) => {
    return (
      <button className="cursor-pointer p-2 pt-1" onClick={handleToggle}>
        {left ? "<" : ">"}
      </button>
    );
  };

  const TabNav = ({ tab, text }) => {
    return (
      <button
        className="cursor-pointer p-2 pt-1"
        onClick={() => setActiveTab(tab)}>
        {text}
      </button>
    );
  };

  return (
    <div
      ref={overlayRef}
      className="absolute top-0 left-0 flex h-screen items-start">
      <div
        className={
          "h-full max-w-lg border-r-2 border-stone-950 bg-stone-50/90 transition-[min-width] delay-0 duration-[.2s] ease-linear dark:border-stone-50 dark:bg-sky-950/90"
          + ((
            overlayVisibility === "expanded"
            || overlayVisibility === "expanding"
          ) ?
            " min-w-lg"
          : " min-w-0")
        }>
        {(overlayVisibility === "collapsing"
          || overlayVisibility === "collapsed") && (
          <>
            <div className="flex justify-end">
              <ToggleButton left={overlayVisibility === "collapsing"} />
            </div>
            <QuickNodes />
          </>
        )}
        {overlayVisibility === "expanding" && (
          <div className="flex justify-end">
            <ToggleButton />
          </div>
        )}
        {overlayVisibility === "expanded" && (
          <>
            <div className="flex">
              <div className="grid flex-grow grid-cols-5 gap-1">
                <TabNav tab="info" text="Info" />
                <TabNav tab="file" text="File" />
                <TabNav tab="nodes" text="Nodes" />
                <TabNav tab="detail" text="Details" />
                <TabNav tab="debug" text="Debug" />
              </div>
              <ToggleButton left />
            </div>
            <div className="h-full overflow-y-scroll">
              {activeTab === "info" && <InfoTab />}
              {activeTab === "file" && <FileTab />}
              {activeTab === "nodes" && <NodesTab />}
              {activeTab === "detail" && <DetailTab />}
              {activeTab === "debug" && <DebugTab />}
            </div>
          </>
        )}
      </div>
    </div>
  );
};
