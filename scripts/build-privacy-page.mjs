import { readFileSync, writeFileSync } from "node:fs";
import { marked } from "marked";

const body = marked.parse(readFileSync("PRIVACY.md", "utf8"));

writeFileSync(
  "site/privacy.html",
  `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>What DevKit stores and sends</title>
    <meta name="description" content="What the DevKit menu bar app keeps on your Mac, and what it sends elsewhere." />
    <link rel="icon" href="icon.png" />
    <link rel="stylesheet" href="style.css" />
  </head>
  <body>
    <header class="menubar"><a class="brand" href="./"><img src="icon.png" alt="" width="20" height="20" />DevKit</a></header>
    <main class="prose">
${body}
    </main>
  </body>
</html>
`,
);
