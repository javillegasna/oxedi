// Assembles the page that tries the element: the page, the built bundle, and the engine's files in
// the layout engine-base expects, as engine-files.ts serves them to the tests.
import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { ENGINE_BASE, engineFiles } from '../engine-files.ts';

const [target] = process.argv.slice(2);
if (target === undefined) throw new Error('try/assemble.ts: name the folder to write, such as ../build/ui-try');

const put = (path: string, body: Uint8Array): void => {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, body);
};

const files = engineFiles();
for (const [path, { body }] of files) put(join(target, ENGINE_BASE, path), body);
copyFileSync('dist/oxedi-viewer.js', join(target, 'oxedi-viewer.js'));
copyFileSync('try/index.html', join(target, 'index.html'));
console.log(`try/assemble.ts: wrote the page, the bundle and ${files.size} engine files into ${target}`);
