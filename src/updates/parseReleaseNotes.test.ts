import { expect, it } from "vitest";
import { parseReleaseNotes } from "./parseReleaseNotes";

it("turns the changelog into headings, text and lists without leftover marks", () => {
  const markdown = "Small **fixes**.\n\n### Fixed\n\n- Reads `lsof` output\n- See [the guide](https://example.com)\n";
  expect(parseReleaseNotes(markdown)).toEqual([
    { kind: "text", text: "Small fixes." },
    { kind: "heading", text: "Fixed" },
    { kind: "list", items: ["Reads lsof output", "See the guide"] },
  ]);
});
