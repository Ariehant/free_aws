// Runs before first paint: marks scripting as available and applies the theme.
(() => {
  const root = document.documentElement;
  root.classList.add("js");
  try {
    const theme = JSON.parse(localStorage.getItem("stepwise.v1") || "{}").theme;
    if (theme === "light" || theme === "dark") root.dataset.theme = theme;
  } catch {
    // Storage can be blocked or damaged; the system theme still applies.
  }
})();
