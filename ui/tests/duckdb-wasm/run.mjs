// Reads every table of every fixture and sample through the oxedi extension built for DuckDB-WASM,
// in headless Chromium, and compares the rows with what the native build gave
// (crates/oxedi_duckdb/test/wasm/golden.json, from the native test with UPDATE_GOLDEN=1).
//
// Usage: node ui/tests/duckdb-wasm/run.mjs EXTENSION
//
// The page is bundled in memory with vite and served from 127.0.0.1 with the viewer's policy:
// scripts and wasm from the same origin only, no 'unsafe-eval', and no connection from the page;
// only the engine's worker may fetch from the same origin, its wasm and the extension. Each file
// reaches the engine as a registered buffer. Any request to another origin, page error, console
// error or policy violation the page's document reports fails the run.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { chromium } from "playwright";
import { build } from "vite";

const HERE = fileURLToPath(new URL(".", import.meta.url));
const ROOT = join(HERE, "../../..");
const DIST = join(HERE, "../../node_modules/@duckdb/duckdb-wasm/dist");
const GOLDEN = JSON.parse(readFileSync(join(ROOT, "crates/oxedi_duckdb/test/wasm/golden.json"), "utf8"));
const CORE_TESTS = join(ROOT, "crates/oxedi_core/tests");
const ROWS = join(ROOT, "build/wasm_eh/rows");
const PATTERN_REFUSAL =
  'read_835: the pattern "fixtures/*.txt" is not expanded in DuckDB-WASM, whose file system cannot list ' +
  "the files a page registered; list the files instead";

const PAGE_POLICY =
  "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; connect-src 'none'; " +
  "base-uri 'none'; form-action 'none'";
const WORKER_POLICY = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'";
const TYPES = { html: "text/html", js: "text/javascript", wasm: "application/wasm" };

const WATCH_POLICY = `window.__violations = [];
document.addEventListener("securitypolicyviolation", (e) => window.__violations.push(e.violatedDirective + " " + e.blockedURI));`;

// The served paths: the bundled page, the engine's files and the extension at every path the
// engine may ask its repository for, which the run records.
async function routes(extension) {
  const bundle = await build({
    root: HERE,
    configFile: false,
    logLevel: "warn",
    build: { write: false, target: "esnext", rollupOptions: { input: join(HERE, "page.html") } },
  });
  const served = new Map(bundle.output.map((item) => [`/${item.fileName}`, item.code ?? item.source]));
  for (const name of ["duckdb-browser-base.worker.js", "duckdb-base.wasm"]) {
    served.set(`/duckdb/${name}`, readFileSync(join(DIST, name)));
  }
  return { served, extension: readFileSync(extension), asked: [] };
}

function respond(site, url, response) {
  const path = url === "/" ? "/page.html" : url;
  const isExtension = path.startsWith("/extensions/") && path.endsWith("/oxedi.duckdb_extension.wasm");
  if (isExtension) site.asked.push(path);
  const body = isExtension ? site.extension : site.served.get(path);
  if (body === undefined) return response.writeHead(404).end();
  const policy = path.endsWith(".worker.js") ? WORKER_POLICY : PAGE_POLICY;
  const type = TYPES[path.split(".").pop()] ?? "application/octet-stream";
  response.writeHead(200, { "content-type": type, "content-security-policy": policy }).end(body);
}

function compare(what, mine, native, failures) {
  const [a, b] = [JSON.stringify(mine), JSON.stringify(native)];
  if (a !== b) failures.push(`${what}\n  DuckDB-WASM: ${a}\n  native:      ${b}`);
  return a === b;
}

// Writes the rows of every table of `file` that differs, one line per row, where the native
// test writes its own with OXEDI_ROWS_DIR, so that a diff of the two folders shows the rows.
async function writeRows(call, label, file, masked, native, failures) {
  const mine = await call("read", file, masked);
  if (compare(`tables of ${label}`, mine, native, failures)) return;
  for (const table of Object.keys(mine).filter((name) => JSON.stringify(mine[name]) !== JSON.stringify(native[name]))) {
    const folder = join(ROWS, label);
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, `${table}.txt`), (await call("lines", file, table, masked)).map((line) => `${line}\n`).join(""));
  }
  failures.push(`the differing tables' rows are in ${ROWS} (under the storage's build in the sandbox); ` +
    "write the native ones with OXEDI_ROWS_DIR=<folder> make duckdb-oracle and diff the two folders");
}

async function check(page, failures) {
  const call = (method, ...args) => page.evaluate(([m, a]) => window.oxediTest[m](...a), [method, args]);
  for (const [file, native] of Object.entries(GOLDEN.files)) {
    await call("register", file, readFileSync(join(CORE_TESTS, file)).toString("base64"));
    await writeRows(call, file, file, false, native, failures);
  }
  await writeRows(call, `masked/${GOLDEN.masked_file}`, GOLDEN.masked_file, true, GOLDEN.masked, failures);
  compare(`COPY of ${GOLDEN.copy_file} (bytes, md5)`, await call("copy", GOLDEN.copy_file), GOLDEN.copy, failures);
  compare("a pattern", await call("pattern"), `Binder Error: ${PATTERN_REFUSAL}`, failures);
  return call("info");
}

// The page's own checks, then any page error, console error or policy violation the page saw.
async function run(page, origin, failures) {
  page.on("pageerror", (error) => failures.push(`page error: ${error.message}`));
  page.on("console", (message) => message.type() === "error" && failures.push(`console: ${message.text()}`));
  await page.addInitScript(WATCH_POLICY);
  await page.goto(origin);
  await page.waitForFunction(() => window.oxediTest !== undefined, null, { timeout: 60_000 });
  const info = await check(page, failures);
  for (const violation of await page.evaluate(() => window.__violations)) failures.push(`policy: ${violation}`);
  return info;
}

async function main(extension) {
  rmSync(ROWS, { recursive: true, force: true });
  const site = await routes(extension);
  const server = createServer((request, response) => respond(site, request.url, response));
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  const origin = `http://127.0.0.1:${server.address().port}`;
  const args = process.env.OXEDI_CHROMIUM_NO_SANDBOX === "1" ? ["--no-sandbox"] : [];
  // The sandbox names its browser, whatever revision the pinned Playwright would download.
  const browser = await chromium.launch({ args, executablePath: process.env.OXEDI_CHROMIUM_EXECUTABLE });
  const failures = [];
  const started = Date.now();
  try {
    const page = await browser.newPage();
    await page.context().route((url) => url.origin !== origin, (route) => {
      failures.push(`a request left the origin: ${route.request().url()}`);
      return route.abort();
    });
    const info = await run(page, origin, failures);
    console.log(`engine ${info.version} on ${info.platform}; extension asked at ${site.asked.join(", ")}`);
    console.log(`${Object.keys(GOLDEN.files).length} files in ${Date.now() - started} ms`);
  } catch (error) {
    failures.push(`the run stopped: ${error.message}`);
  } finally {
    await browser.close();
    server.close();
  }
  return failures;
}

const failures = await main(process.argv[2]);
for (const failure of failures) console.error(`duckdb-wasm-test: ${failure}`);
process.exit(failures.length === 0 ? 0 : 1);
