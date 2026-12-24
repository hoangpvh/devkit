import { parseReleaseNotes, type NoteBlock } from "./parseReleaseNotes";

function Block({ block }: { block: NoteBlock }) {
  if (block.kind === "list") {
    return (
      <ul>
        {block.items.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    );
  }
  return block.kind === "heading" ? <h3>{block.text}</h3> : <p>{block.text}</p>;
}

export function ReleaseNotes({ markdown }: { markdown: string }) {
  return (
    <div className="release-notes">
      {parseReleaseNotes(markdown).map((block, index) => (
        <Block key={index} block={block} />
      ))}
    </div>
  );
}
