import { useContext } from "react";
import { create } from "zustand";
import { InfoTab } from "./InfoTab";
import { FileTab } from "./FileTab";
import { NodesTab } from "./NodesTab";
import { DetailTab } from "./DetailTab";
import { ErrorsTab } from "./ErrorsTab";
import { QuickNodes } from "./QuickNodes";
import { RefContext } from "../App";
import { useStore as useCanvasStore } from "../canvas/CanvasStore";

export const useStore = create((set) => ({
  toolbarVisibility: "collapsed", // 'expanded' | 'collapsing' | 'collapsed' | 'expanding'
  activeTab: "info", // 'info' | 'file' | 'nodes' | 'detail' | 'errors'
  setToolbarVisibility: (toolbarVisibility) =>
    set(() => ({ toolbarVisibility })),
  setActiveTab: (activeTab) => set(() => ({ activeTab })),
}));

export const toolbarCollapseHelper = () => {
  const transitionDuration = 200;
  const toolbarVisibility = useStore.getState().toolbarVisibility;

  const collapse = async () => {
    if (toolbarVisibility === "expanded") {
      useStore.setState({ toolbarVisibility: "collapsing" });
      await new Promise((resolve) => setTimeout(resolve, transitionDuration));
      useStore.setState({ toolbarVisibility: "collapsed" });
    }
  };

  const expand = async () => {
    if (toolbarVisibility === "collapsed") {
      useStore.setState({ toolbarVisibility: "expanding" });
      await new Promise((resolve) => setTimeout(resolve, transitionDuration));
      useStore.setState({ toolbarVisibility: "expanded" });
    }
  };

  return {
    collapse,
    expand,
  };
};

export const Toolbar = () => {
  const { toolbarRef } = useContext(RefContext);
  const { collapse, expand } = toolbarCollapseHelper();
  const toolbarVisibility = useStore((s) => s.toolbarVisibility);
  const activeTab = useStore((s) => s.activeTab);
  const setActiveTab = useStore((s) => s.setActiveTab);
  const showTrash = useCanvasStore((s) => s.showTrash);

  const handleToggleCollapse = async () => {
    if (toolbarVisibility === "collapsed") {
      expand();
    } else {
      collapse();
    }
  };

  const ToggleCollapseButton = ({ left }) => {
    return (
      <button
        className="cursor-pointer p-2 pt-1"
        onClick={handleToggleCollapse}>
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
      ref={toolbarRef}
      className="absolute top-0 left-0 flex h-screen items-start">
      <div
        style={{
          transition: "min-width 0.2s, border-color 0.5s",
        }}
        className={
          "h-full max-w-lg border-r-2 bg-stone-50/90 delay-0 ease-linear dark:bg-sky-950/90"
          + ((
            toolbarVisibility === "expanded"
            || toolbarVisibility === "expanding"
          ) ?
            " min-w-lg"
          : " min-w-0")
          + (showTrash ?
            " border-rose-600 dark:border-red-600"
          : " border-stone-950 dark:border-stone-50")
        }>
        {(toolbarVisibility === "collapsing"
          || toolbarVisibility === "collapsed") && (
          <>
            <div
              className={
                "flex justify-end"
                + (toolbarVisibility === "collapsing" ? " invisible" : "")
              }>
              <ToggleCollapseButton />
            </div>
            <QuickNodes />
          </>
        )}
        {toolbarVisibility === "expanding" && (
          <div className="flex justify-end">
            <ToggleCollapseButton />
          </div>
        )}
        {toolbarVisibility === "expanded" && (
          <>
            <div className="flex">
              <div className="grid flex-grow grid-cols-5 gap-1">
                <TabNav tab="info" text="Info" />
                <TabNav tab="file" text="File" />
                <TabNav tab="nodes" text="Nodes" />
                <TabNav tab="detail" text="Details" />
                <TabNav tab="errors" text="Errors" />
              </div>
              <ToggleCollapseButton left />
            </div>
            <div className="h-full overflow-y-scroll">
              {activeTab === "info" && <InfoTab />}
              {activeTab === "file" && <FileTab />}
              {activeTab === "nodes" && <NodesTab />}
              {activeTab === "detail" && <DetailTab />}
              {activeTab === "errors" && <ErrorsTab />}
            </div>
          </>
        )}
      </div>
    </div>
  );
};
