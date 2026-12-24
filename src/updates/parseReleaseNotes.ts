export type NoteBlock = { kind: "heading" | "text"; text: string } | { kind: "list"; items: string[] };

const withoutInlineMarks = (text: string) =>
  text.replace(/\[([^\]]+)\]\([^)]+\)/g, "$1").replace(/(\*\*|`)(.+?)\1/g, "$2");

/** Understands the small part of Markdown that CHANGELOG.md uses. */
export function parseReleaseNotes(markdown: string): NoteBlock[] {
  const blocks: NoteBlock[] = [];
  for (const line of markdown.split("\n").map((raw) => raw.trim())) {
    if (!line) continue;
    const heading = /^#+\s+(.*)/.exec(line);
    const item = /^[-*]\s+(.*)/.exec(line);
    const previous = blocks[blocks.length - 1];
    if (heading) blocks.push({ kind: "heading", text: withoutInlineMarks(heading[1]) });
    else if (item && previous?.kind === "list") previous.items.push(withoutInlineMarks(item[1]));
    else if (item) blocks.push({ kind: "list", items: [withoutInlineMarks(item[1])] });
    else blocks.push({ kind: "text", text: withoutInlineMarks(line) });
  }
  return blocks;
}
