import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
const client = new Client({ name: "docs", version: "1" });
await client.connect(
  new StdioClientTransport({
    command: "docs/tools/node_modules/.bin/tui-test-mcp",
  }),
);
const call = async (name, args = {}) => {
  let r = await client.callTool({ name, arguments: args });
  if (r.isError) throw Error(r.content[0].text);
  return r.structuredContent || JSON.parse(r.content[0].text);
};
import fs from "node:fs";
import http from "node:http";
const server = http
  .createServer((req, res) => {
    res.writeHead(200, { "Content-Length": 100000 });
    let i = 0;
    const t = setInterval(() => {
      res.write(Buffer.alloc(1000));
      if (++i === 100) {
        clearInterval(t);
        res.end();
      }
    }, 25);
    res.on("close", () => clearInterval(t));
  })
  .listen(0, "127.0.0.1");
try {
  const targets = JSON.parse(fs.readFileSync("tui-test.config.json")).targets;
  for (let target of process.argv.length > 2
    ? process.argv.slice(2)
    : Object.keys(targets).slice(1)) {
    const sessionId = "doc-" + target;
    try {
      let launch = { target };
      if (target === "pipe")
        launch = {
          command: "/bin/sh",
          args: ["-c", 'printf "Hello, Rust!" | target/debug/pipe'],
        };
      if (target === "progress-download")
        launch = {
          command: process.cwd() + "/target/debug/progress-download",
          args: [
            "--url",
            "http://127.0.0.1:" + server.address().port + "/sample.bin",
          ],
          isolation: { workingDirectory: { mode: "temp" } },
        };
      await call("launch_tui", {
        ...launch,
        cols: target.startsWith("progress-") ? 42 : 80,
        sessionId,
        mode: "buffer",
        env: {
          HOME: process.cwd() + "/examples",
          TERM: "xterm-256color",
          COLORTERM: "truecolor",
          CLICOLOR_FORCE: "1",
        },
      });
      await new Promise((r) =>
        setTimeout(
          r,
          {
            "progress-static": 2250,
            "progress-animated": 2650,
            "progress-download": 1400,
            http: 350,
          }[target] || 500,
        ),
      );
      const out = await call("close_session", {
        sessionId,
        captureArtifacts: true,
      });
      console.log(
        target,
        fs
          .readFileSync(out.files.screen, "utf8")
          .trim()
          .replace(/\s+/g, " ")
          .slice(0, 78),
      );
    } catch (e) {
      console.error(target, e.message);
      process.exitCode = 1;
    }
  }
} finally {
  server.close();
  await client.close();
}
