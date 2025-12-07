import { useEffect } from "react";
import { create } from "zustand";

const useStore = create((set) => ({
  nightMode: true,
  setNightMode: (mode) => set({ nightMode: mode }),
}));

export const useDarkMode = () => {
  const darkMode = useStore((s) => s.nightMode);
  const setDarkMode = useStore((s) => s.setNightMode);

  useEffect(() => {
    // relies on this class being set in earlier (see script in head of index.html)
    const isDark = document.documentElement.classList.contains("dark");
    setDarkMode(isDark);
  }, []);

  const toggleDarkMode = () => {
    setDarkMode(!darkMode);
    localStorage.setItem("color-theme", darkMode ? "light" : "dark");
    document.documentElement.classList.toggle("dark");
    const prismThemeLink = document.getElementById('prism-theme');
    prismThemeLink.href = darkMode ? '/prism_light.css' : '/prism_dark.css';
  };

  return {
    darkMode,
    toggleDarkMode,
  };
};
