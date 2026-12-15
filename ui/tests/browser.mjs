// What the browser tests that run from node share: the Chromium the environment names, and a page
// that cannot reach another origin.
import { chromium } from "playwright";

/** Headless Chromium; the sandbox turns its own sandbox off and names its browser in the environment. */
export function launchChromium() {
  const args = process.env.OXEDI_CHROMIUM_NO_SANDBOX === "1" ? ["--no-sandbox"] : [];
  return chromium.launch({ args, executablePath: process.env.OXEDI_CHROMIUM_EXECUTABLE });
}

/** A page of `browser` whose requests to an origin other than `origin` are aborted and passed to `left`. */
export async function pageWithin(browser, origin, left) {
  const page = await browser.newPage();
  await page.context().route((url) => url.origin !== origin, (route) => {
    left(route.request().url());
    return route.abort();
  });
  return page;
}
