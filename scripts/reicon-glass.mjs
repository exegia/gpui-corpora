// Reproduce the official Reicon glass exports with the app primary palette.
import { readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { convert } from './reicon-glass-convert.mjs';
const dir = process.argv[2];
if (!dir) throw new Error('Pass the unpacked reicon 1.2.5 package directory');
const pkg = JSON.parse(await readFile(resolve(dir, 'package.json'), 'utf8'));
if (pkg.version !== '1.2.5') throw new Error('Expected reicon 1.2.5');
for (const [name, source] of Object.entries({home:'Home', compass:'Compass', folder:'Folder', user:'User'})) {
  const { default: icon } = await import(pathToFileURL(resolve(dir, 'icons', source + '.js')));
  for (const [mode, color] of Object.entries({light:'#4f39f6', dark:'#6260ff'})) {
    const svg = convert(icon.iconData.F, {color, size:96, id:`corpora_${name}_${mode}`});
    const output = new URL(`../crates/corpora_ui/assets/reicon-glass/${name}-${mode}`, import.meta.url);
    await writeFile(new URL(output.href + '.svg'), svg);
  }
}
