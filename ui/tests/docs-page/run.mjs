// Usage: node ui/tests/docs-page/run.mjs SITE FOLDER. Opens the built documentation's viewer page in
// headless Chromium, laid out as gh-pages is, and loads the sample on the real engine.
import { existsSync, readFileSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join } from "node:path";

import { launchChromium, pageWithin } from "../browser.mjs";

const VERSION = "/oxedi/dev/";
const PAGE = "start/viewer/";
const VIEWS = ["Loops", "Diagnostics", "Text", "SQL"];
const SCHEMES = [["slate", "dark"], ["default", "light"]];
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".wasm": "application/wasm" };

// The folder the page asks its bundle at, resolved as a browser resolves it from the page's URL.
function mountOf(site) {
  const page = join(site, PAGE, "index.html");
  if (!existsSync(page)) throw new Error(`no ${page} · build the site first with: make docs`);
  const src = /<script type="module" src="([^"]*oxedi-viewer\.js)"/.exec(readFileSync(page, "utf8"))?.[1];
  if (src === undefined) throw new Error(`${page} loads no oxedi-viewer.js · docs/overrides/viewer.html writes that script, and docs/start/viewer.md names the template`);
  return new URL(".", new URL(src, `http://site${VERSION}${PAGE}`)).pathname;
}

// Serves each [mount, folder] pair and lists every path asked in `asked`; a folder's path gives its index.html.
function serve(roots, asked) {
  return createServer((request, response) => {
    const path = decodeURIComponent(new URL(request.url, "http://site").pathname);
    asked.push(path);
    const [mount, folder] = roots.find(([prefix]) => path.startsWith(prefix)) ?? [];
    const file = mount === undefined || path.includes("..") ? "" : join(folder, path.slice(mount.length), path.endsWith("/") ? "index.html" : "");
    if (file === "" || !existsSync(file) || !statSync(file).isFile()) return response.writeHead(404).end();
    response.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream" }).end(readFileSync(file));
  });
}

// The sample opens in the frame; the first file asks only for the engine's three files, under the mount.
async function openSample(page, mount, asked, failures) {
  const before = asked.length;
  await page.getByRole("button", { name: "Try the sample" }).click();
  const shown = page.locator('[part="frame"], ox-alert').first();
  await shown.waitFor({ timeout: 60_000 });
  if ((await page.locator('[part="frame"]').count()) === 0) throw new Error(`the sample did not open: ${await shown.innerText()}`);
  const engine = asked.slice(before);
  if (engine.length !== 3 || !engine.every((path) => path.startsWith(`${mount}engine/`))) {
    failures.push(`the first file asked for ${engine.join(", ") || "nothing"}; expected the engine's three files under ${mount}engine/`);
  }
}

// What the page says makes no request once the engine has loaded: views, a statement, the mask, another file.
async function useWithoutRequests(page, asked, failures) {
  const loaded = asked.length;
  for (const view of VIEWS) await page.getByRole("tab", { name: view }).click();
  await page.getByRole("button", { name: "Claims and their payment" }).click();
  await page.getByRole("button", { name: /^Run/ }).click();
  await page.getByRole("grid", { name: "Result" }).waitFor();
  await page.getByRole("switch", { name: "Mask patient data" }).click();
  await page.getByRole("tab", { name: "Text" }).click();
  await page.getByText("ST*835*0001*005010X221A1~").waitFor();
  await page.getByRole("button", { name: /^Close / }).click();
  await page.getByRole("button", { name: "Try the sample" }).click();
  await page.locator('[part="frame"]').waitFor();
  if (asked.length !== loaded) failures.push(`requests after the engine had loaded: ${asked.slice(loaded).join(", ")}`);
}

// The theme's toggle sets the page's colour scheme, which the element follows.
async function followsTheme(page, failures) {
  for (const [palette, scheme] of SCHEMES) {
    await page.locator(`input[data-md-color-scheme="${palette}"]`).evaluate((input) => input.click());
    const actual = await page.locator("oxedi-viewer").evaluate((viewer) => getComputedStyle(viewer).colorScheme);
    if (actual !== scheme) failures.push(`with the theme's ${palette} palette the viewer's color-scheme is ${actual}, expected ${scheme}`);
  }
}

async function main(site, folder) {
  const mount = mountOf(site);
  const asked = [];
  const server = serve([[VERSION, site], [mount, folder]], asked);
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  const origin = `http://127.0.0.1:${server.address().port}`;
  const browser = await launchChromium();
  const failures = [];
  try {
    // The theme asks other origins for its fonts and the repository's figures; none is reached here.
    const page = await pageWithin(browser, origin, () => {});
    page.on("pageerror", (error) => failures.push(`page error: ${error.message}`));
    await page.goto(`${origin}${VERSION}${PAGE}`, { waitUntil: "networkidle" });
    await openSample(page, mount, asked, failures);
    await useWithoutRequests(page, asked, failures);
    await followsTheme(page, failures);
    const width = await page.locator("oxedi-viewer").evaluate((viewer) => Math.round(viewer.getBoundingClientRect().width));
    console.log(`docs-viewer-test: the sample opened from ${mount}; the viewer is ${width} px wide in a ${page.viewportSize().width} px window`);
  } catch (error) {
    failures.push(`the run stopped: ${error.message}`);
  } finally {
    await browser.close();
    server.close();
  }
  return failures;
}

const [site, folder] = process.argv.slice(2);
if (folder === undefined) throw new Error("usage: node ui/tests/docs-page/run.mjs SITE FOLDER, such as site build/oxedi-viewer");
const failures = await main(site, folder);
for (const failure of failures) console.error(`docs-viewer-test: ${failure}`);
process.exit(failures.length === 0 ? 0 : 1);
