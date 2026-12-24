import fs from "node:fs";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import vm from "node:vm";
import path from "node:path";
import xterm from "@xterm/headless";
import { Window } from "happy-dom";
import highlight from "highlight.js/lib/core";
import rust from "highlight.js/lib/languages/rust";
highlight.registerLanguage("rust", rust);
const read = (file) => fs.readFileSync(file, "utf8");
const write = (name, value) =>
  fs.writeFileSync(
    "docs/" + name + ".js",
    "const " + name + " = " + JSON.stringify(value, null, 1) + ";\n",
  );

// The MCP screen text drops ANSI styles. Replay its transcript to retain cell colors.
async function screen(id) {
  const dir = "artifacts/tui-test/doc-" + id;
  const latest =
    dir +
    "/" +
    fs
      .readdirSync(dir)
      .filter((s) => /^\d{4}-/.test(s))
      .sort()
      .pop();
  const { dimensions } = JSON.parse(read(latest + "/metadata.json"));
  const term = new xterm.Terminal({ ...dimensions, allowProposedApi: true });
  await new Promise((done) =>
    term.write(read(latest + "/transcript.ansi"), done),
  );
  const rows = [];
  for (let y = 0; y < term.rows; y++) {
    const line = term.buffer.active.getLine(y);
    let groups = [];
    for (let x = 0; x < term.cols; x++) {
      const c = line.getCell(x);
      if (!c.getWidth()) continue;
      const fg = c.isFgRGB()
        ? "#" + c.getFgColor().toString(16).padStart(6, "0")
        : "";
      const bg = c.isBgRGB()
        ? "#" + c.getBgColor().toString(16).padStart(6, "0")
        : "";
      // Preserve the terminal's cell count when browser fallback fonts differ.
      const text = c.getChars() || " ";
      if (c.getWidth() !== 1 || text.length !== 1) {
        groups.push([text, fg, bg, c.getWidth()]);
        continue;
      }
      if (
        !groups.length ||
        groups.at(-1)[3] ||
        groups.at(-1)[1] !== fg ||
        groups.at(-1)[2] !== bg
      )
        groups.push(["", fg, bg]);
      groups.at(-1)[0] += text;
    }
    while (groups.length) {
      const last = groups.at(-1);
      if (!last[2]) last[0] = last[0].trimEnd();
      if (last[0]) break;
      groups.pop();
    }
    rows.push(groups);
  }
  term.dispose();
  while (rows.length && !rows.at(-1).length) rows.pop();
  while (rows.length && !rows[0].length) rows.shift();
  if (!rows.length) throw Error("Empty capture " + id);
  return rows;
}
const examples = {};
const { packages } = JSON.parse(
  execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1"]),
);
for (const [id, target] of Object.entries(
  JSON.parse(read("tui-test.config.json")).targets,
)) {
  if (id === "bubbletea-rs") continue;
  const source = read("examples/" + id + "/main.rs");
  examples[id] = {
    pkg: target.build.at(-1),
    bin: path.basename(target.launch[0]),
    screen: await screen(id),
    source: highlight.highlight(source, { language: "rust" }).value,
  };
}
const ids = vm.runInNewContext(
  read("docs/catalog.js") + ";catalog.map(row=>row[0])",
);
assert.deepEqual(
  Array.from(ids).sort(),
  Object.keys(examples).sort(),
  "Catalog and TUI targets differ",
);
for (const { pkg, bin } of Object.values(examples)) {
  assert(
    packages
      .find((p) => p.name === pkg)
      ?.targets.some((t) => t.name === bin && t.kind.includes("bin")),
    "Unknown Cargo binary " + pkg + "/" + bin,
  );
}
// Extract public declarations and their summaries, excluding blanket trait impls.
const api = [];
const browser = new Window({
  settings: {
    disableJavaScriptEvaluation: true,
    disableCSSFileLoading: true,
    disableJavaScriptFileLoading: true,
  },
});
const parser = new browser.DOMParser();
const signature = (node) =>
  node.textContent
    .replace(/(\S)where\n/g, "$1\nwhere\n")
    .replace(/Show \d+ (fields|methods|variants)/g, "");
const root = "target/doc/bubbletea_rs";
for (const file of fs.readdirSync(root, { recursive: true }).sort()) {
  if (!/^(\w+\/)?(struct|enum|fn|trait|type)\.\w+\.html$/.test(file)) continue;
  const doc = parser.parseFromString(read(root + "/" + file), "text/html");
  const [kind, name] = path.basename(file).split(".");
  const module = file.includes("/") ? file.split("/")[0] : "";
  if (module === "prelude") continue;
  const summary = (node) =>
    node?.querySelector("p")?.textContent.replace(/\s+/g, " ").trim() || "";
  const methods = [];
  for (const node of doc.querySelectorAll(
    'section[id^="method."],section[id^="tymethod."]',
  )) {
    const sig = signature(node.querySelector("h4"));
    if (
      sig.startsWith("pub ") ||
      (kind === "trait" && !node.closest(".trait-implementation"))
    )
      methods.push([sig, summary(node.parentElement.nextElementSibling)]);
  }
  const snippet = doc
    .querySelector("main .docblock")
    ?.querySelector("pre.rust-example-rendered code")?.textContent;
  api.push({
    example: snippet
      ? highlight.highlight(snippet, { language: "rust" }).value
      : undefined,
    name,
    module,
    kind,
    signature: signature(doc.querySelector(".item-decl")),
    description: summary(doc.querySelector("main .docblock")),
    methods,
  });
}
await browser.close();
assert(
  api.some(
    (item) =>
      item.name === "ProgramBuilder" &&
      item.methods.some(([sig]) => sig.includes("with_model_and_cmd")),
  ),
  "Rebuild rustdoc before generating the API",
);
write("examples", examples);
write("reference", api);
