import { vi } from "vitest";

const EDGE_WEBVIEW =
  "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0";

export const pretendToBeWindows = () => vi.spyOn(navigator, "userAgent", "get").mockReturnValue(EDGE_WEBVIEW);
