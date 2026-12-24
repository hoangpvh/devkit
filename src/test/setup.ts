import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach } from "vitest";

// jsdom has no layout, so it leaves this out.
Element.prototype.scrollIntoView = () => undefined;

const pendingPromises = () => new Promise((resolve) => setTimeout(resolve, 0));

afterEach(async () => {
  cleanup();
  await pendingPromises();
  clearMocks();
  localStorage.clear();
});
