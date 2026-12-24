const $ = (s) => document.querySelector(s);
const main = $("main");
const repo = "https://github.com/whit3rabbit/bubbletea-rs";
const esc = (s) =>
  s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
const icon = (path) =>
  `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${path}"/></svg>`;
const arrow = icon("M5 12h14m-6-6 6 6-6 6");
const copy = icon("M9 9h11v12H9zM5 15H3V3h11v2");
const search = (label) =>
  `<label class="search">${icon("M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0m-2 5 6 6")}<input type="search" placeholder="${label}" aria-label="${label}"><kbd>/</kbd></label>`;
function theme(dark) {
  document.documentElement.classList.toggle("dark", dark);
  $("#theme").innerHTML = icon(
    dark
      ? "M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1"
      : "M21 13A9 9 0 0 1 11 3a9 9 0 1 0 10 10Z",
  );
}
theme(localStorage.theme === "dark");
$("#theme").onclick = () => {
  theme(!document.documentElement.classList.contains("dark"));
  localStorage.theme = document.documentElement.className;
};
document.addEventListener("keydown", (e) => {
  if (
    e.key === "/" &&
    !e.metaKey &&
    !e.ctrlKey &&
    $("input") &&
    e.target !== $("input")
  ) {
    e.preventDefault();
    $("input").focus();
  }
});
function terminal(id, small = false) {
  let rows = examples[id].screen;
  if (small)
    rows = rows.slice(0, { textinputs: 5, table: 13, tabs: 9 }[id] || 7);
  const width = Math.max(
    ...rows.map((row) =>
      row.reduce((n, [s, , , cells]) => n + (cells ?? s.length), 0),
    ),
  );
  const html = rows
    .map((row) =>
      row
        .map(([s, fg, bg, cells]) => {
          if (["#585858", "#777777", "#808080"].includes(fg)) fg = "#adaaba";
          return fg || bg || cells
            ? `<span style="${cells ? `display:inline-block;width:${cells}ch;text-align:center;` : ""}${fg ? "color:" + fg + ";" : ""}${bg ? "background:" + bg : ""}">${esc(s)}</span>`
            : esc(s);
        })
        .join(""),
    )
    .join("\n");
  return `<div class="terminal${id === "table-resize" ? " cell-grid" : ""}"><div class="dots" aria-hidden="true"><i></i><i></i><i></i></div><pre style="--size:${146 / width}cqw">${html}</pre></div>`;
}
const categories = [
  "All",
  "Basics",
  "Input",
  "Lists",
  "Layout",
  "Feedback",
  "Commands",
  "Terminal",
];
let filter = "All",
  query = "",
  apiQuery = "";
function gallery() {
  main.innerHTML = `<section class="intro"><div><h1>Examples</h1><p>Explore ${catalog.length} Rust examples with terminal previews and source code.</p></div><img src="tea.svg" alt=""></section>
 <div class="tools"><div class="filters">${categories.map((c) => `<button>${c}</button>`).join("")}</div>${search("Search examples")}</div><div class="grid"></div>`;
  $("input").value = query;
  function show() {
    for (const b of document.querySelectorAll(".filters button"))
      b.setAttribute("aria-pressed", b.textContent === filter);
    const matches = catalog.filter(
      (item) =>
        (filter === "All" || item[1] === filter) &&
        item.join(" ").toLowerCase().includes(query.toLowerCase().trim()),
    );
    $(".grid").innerHTML =
      matches
        .map(
          ([id, category, title, desc]) =>
            `<a class="card" href="#example/${id}">${terminal(id, true)}<div class="caption"><h2>${title}${arrow}</h2><p>${desc}</p></div></a>`,
        )
        .join("") ||
      '<p class="empty">No examples match. <button>Clear filters</button></p>';
    if ($(".empty button"))
      $(".empty button").onclick = () => {
        filter = "All";
        query = $("input").value = "";
        show();
      };
  }
  $(".filters").onclick = (e) => {
    if (e.target.tagName === "BUTTON") {
      filter = e.target.textContent;
      show();
    }
  };
  $("input").oninput = (e) => {
    query = e.target.value;
    show();
  };
  show();
}
function block(title, html) {
  return `<div class="block"><div>${title}<button aria-label="Copy ${title}">${copy} Copy</button></div><pre tabindex="0"><code>${html}</code></pre></div>`;
}
main.addEventListener("click", async (e) => {
  const b = e.target.closest(".block button");
  if (!b) return;
  const code = b.closest(".block").querySelector("code");
  try {
    await navigator.clipboard.writeText(code.textContent);
    b.textContent = "Copied";
  } catch {
    window.getSelection().selectAllChildren(code);
    b.textContent = "Selected";
  }
  setTimeout(() => (b.innerHTML = copy + " Copy"), 1600);
});
function example([id, category, title, desc, tip]) {
  const { pkg, bin, source } = examples[id];
  let cmd = "cargo run -p " + pkg + " --bin " + bin;
  if (id === "pipe") cmd = 'printf "Hello, Rust!" | ' + cmd;
  if (id === "progress-download")
    cmd =
      "cargo build -p " +
      pkg +
      '\nprogram="$PWD/target/debug/' +
      bin +
      '"\n(cd "$(mktemp -d)" && "$program" --url https://raw.githubusercontent.com/whit3rabbit/bubbletea-rs/main/README.md)';
  main.innerHTML = `<article><a href="#examples">← Examples</a> / ${category}<h1>${title}</h1><p>${desc}</p>
 ${terminal(id)}
 <h2>Run it</h2><p>From the <a href="#guide">workspace root</a>, run this in your terminal.</p>
 ${block("Shell", esc(cmd))}<p>${tip}</p>
 <h2>Source code</h2><p><a href="${repo}/tree/main/examples/${id}">View the project on GitHub ↗</a></p>
 ${block("main.rs", source)}</article>`;
}
function guide() {
  main.innerHTML = `<article><h1>Getting started</h1>
 <p>Build a terminal app in Rust with bubbletea-rs. Start with a countdown that updates once a second and exits at zero.</p>
 <h2>Run the countdown</h2><p>Install <a href="https://rustup.rs/">Rust and Cargo</a> and Git. These examples use the workspace on main, including changes since 0.1.0.</p>
 ${block("Shell", "git clone " + repo + ".git\ncd bubbletea-rs\ncargo run -p simple-example --bin simple")}
 ${terminal("simple")}
 <h2>Follow one tick</h2>
 <p>The <a href="#api/Model">Model</a> trait connects three methods. In <a href="#example/simple">simple/main.rs</a>, the entire state is one integer.</p>
 <ol><li><code>init()</code> starts at five and returns a command that sleeps for one second. The runtime draws the first frame automatically.</li>
 <li><code>update()</code> receives a <code>TickMsg</code>, subtracts one and schedules the next tick. At zero it returns <code>Some(quit())</code>.</li>
 <li><code>view()</code> formats the current number as a string. The runtime writes the changed lines to the terminal.</li></ol>
 <p>Change <code>SimpleModel(5)</code> to <code>SimpleModel(10)</code> and run it again. Press q to exit early. A graceful exit returns the final model, as shown in <a href="#example/result">Return a choice</a>.</p>
 <h2>Choose a command</h2>
 <p>Use <a href="#api/tick">tick</a> for a single delay. The <a href="#example/spinner">spinner</a> schedules one more tick after each frame. Calling <code>every()</code> on each frame would create a growing number of repeating timers.</p>
 <p>Use <a href="#api/batch">batch</a> for independent commands and <a href="#api/sequence">sequence</a> when order matters. See <a href="#example/sequence">how a sequence waits for a batch</a>.</p>
 <h2>New on main</h2>
 <p>These APIs are unreleased. Use <a href="#api/with_model_and_cmd">with_model_and_cmd</a> to supply state and a startup command. Call <code>handle()</code> before <code>run()</code> to send typed messages from another task through <a href="#api/ProgramHandle">ProgramHandle</a>.</p>
 <p>Use <a href="#api/KeyMsg">KeyMsg</a> helpers like <code>key.is_char('q')</code> for plain keys. Use <a href="#api/perform">perform</a> to turn a future’s result into a message. File logging requires the <code>logging</code> feature.</p>
 <a href="#examples">Browse all examples →</a></article>`;
}
function api(name) {
  main.innerHTML = `<article><h1>API reference</h1><p>Rust declarations, summaries and examples generated from main, with all features enabled. Includes unreleased changes. <a href="https://docs.rs/bubbletea-rs/">Published rustdoc ↗</a></p>${search("Search types, functions and methods")}<section id="items"></section></article>`;
  const input = $("input");
  input.value = name || apiQuery;
  function show() {
    const q = input.value.toLowerCase().trim();
    const items = reference.filter((a) =>
      [a.name, a.module, ...a.methods.map((m) => m[0])]
        .join(" ")
        .toLowerCase()
        .includes(q),
    );
    const rank = (a) =>
      a.name.toLowerCase() === q
        ? -1
        : [
            "Model",
            "Program",
            "ProgramBuilder",
            "ProgramHandle",
            "Msg",
            "Cmd",
            "KeyMsg",
          ].indexOf(a.name) + 1 || 20;
    items.sort((a, b) => rank(a) - rank(b));
    $("#items").innerHTML =
      items
        .map(
          (a) =>
            `<details ${q && (items.length === 1 || rank(a) === -1 || a.methods.some((m) => m[0].includes("fn " + q))) ? "open" : ""}><summary><code>${a.module || "bubbletea_rs"}::<b>${a.name}</b></code></summary><p>${esc(a.description)}</p>${block(a.kind, esc(a.signature))}${a.example ? block("Rust example", a.example) : ""}${a.methods.map(([sig, desc]) => `<section><code>${esc(sig)}</code><p>${esc(desc)}</p></section>`).join("")}</details>`,
        )
        .join("") || "<p>No matching items. Try Model or tick.</p>";
  }
  input.oninput = () => {
    apiQuery = input.value;
    show();
  };
  show();
}
let galleryScroll = 0;
history.scrollRestoration = "manual";
main.addEventListener("click", (e) => {
  if (e.target.closest(".card")) galleryScroll = scrollY;
});
function route() {
  const [page, id] = location.hash.slice(1).split("/");
  const item = page === "example" && catalog.find((a) => a[0] === id);
  const tab = ["api", "guide"].includes(page) ? page : "examples";
  for (const a of document.querySelectorAll("nav a"))
    if (a.hash === "#" + tab) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  if (tab !== "examples") galleryScroll = 0;
  if (item) example(item);
  else if (tab === "guide") guide();
  else if (tab === "api") api(id);
  else gallery();
  document.title = $("h1").textContent + " · bubbletea-rs";
  main.focus({ preventScroll: true });
  window.scrollTo(0, !item && tab === "examples" ? galleryScroll : 0);
}
window.addEventListener("hashchange", route);
route();
