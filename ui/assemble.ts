// Assembles the folder a page loads the element from: the built bundle beside the engine's files, in
// the layout engine-base expects under engine/. With a page named, the folder also serves it as index.html.
import { copyFileSync, existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { ENGINE_BASE, engineFiles } from './engine-files.ts';

const BUNDLE = 'oxedi-viewer.js';
const USAGE = 'usage: bun assemble.ts FOLDER [PAGE], such as ../build/ui-try try/index.html';

const [target, page] = process.argv.slice(2);
if (target === undefined) throw new Error(`assemble.ts: no folder to write was named · ${USAGE}`);

// The folder holds only what this run writes, so only an empty one or an earlier assembly is cleared.
if (existsSync(target) && readdirSync(target).length > 0 && !existsSync(join(target, BUNDLE))) {
  throw new Error(`assemble.ts: ${target} holds files and no ${BUNDLE}, so this script did not write it · name an empty or a new folder`);
}
rmSync(target, { recursive: true, force: true });

const put = (path: string, body: Uint8Array): void => {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, body);
};

const files = engineFiles();
for (const [path, { body }] of files) put(join(target, ENGINE_BASE, path), body);
copyFileSync(join('dist', BUNDLE), join(target, BUNDLE));
if (page !== undefined) copyFileSync(page, join(target, 'index.html'));
console.log(`assemble.ts: wrote ${page ?? 'no page'}, the bundle and ${files.size} engine files into ${target}`);
