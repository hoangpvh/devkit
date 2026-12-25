const BROWSER_KEYS = new Set(["F3", "F5", "F7"]);
const BROWSER_KEYS_WITH_CTRL = new Set(["f", "g", "j", "p", "r", "s", "u"]);

const isEditable = (target: EventTarget | null) =>
  target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;

/** WebView2 keeps the browser's own menu, search, print and reload, which make no sense in an app window. */
export function blockBrowserDefaults() {
  window.addEventListener("contextmenu", (event) => {
    if (!isEditable(event.target)) event.preventDefault();
  });
  window.addEventListener("keydown", (event) => {
    if (BROWSER_KEYS.has(event.key) || (event.ctrlKey && BROWSER_KEYS_WITH_CTRL.has(event.key.toLowerCase()))) {
      event.preventDefault();
    }
  });
}
