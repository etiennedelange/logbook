/**
 * The licences of everything inside the Windows exe: app/THIRD_PARTY_NOTICES.txt, which the app embeds and About opens.
 *
 *   pnpm notices            rewrite the file (after a dependency change; the Release workflow does it too)
 *   pnpm notices --check    fail if the file is out of date (CI runs this)
 *
 * MIT, BSD, Apache-2.0 and the rest ask that their copyright and licence text go along with a copy of the software.
 * The list is the crates the Windows build links (`cargo tree` for that target, without build tools and proc macros),
 * and the texts are the ones in each crate's own folder, so nothing here is typed in by hand.
 */
import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { argv } from 'node:process';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const TARGET = 'x86_64-pc-windows-msvc';
const LICENCE_FILE = /^(un)?(licen[cs]e|copying|copyright|notice)/i;
const APACHE = /Apache License\s+Version 2\.0/;
const mit = (authors) => `MIT License

Copyright (c) ${authors}

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.`;
const RULE = '='.repeat(80);

function cargo(...args) {
  const r = spawnSync('cargo', args, { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
  if (r.status !== 0) throw new Error(`cargo ${args.join(' ')} failed: ${r.stderr || r.error}`);
  return r.stdout;
}

/** `name version` of each crate in `cargo tree --prefix none`, once each, without this repo's own (they carry a path). */
export function parseTree(text) {
  const lines = text.split('\n').map((l) => l.replace(/ \(\*\)$/, '').trim());
  const crates = lines.filter((l) => l && !/\((proc-macro|\/|[A-Za-z]:\\)/.test(l));
  return [...new Set(crates.map((l) => l.split(' ').slice(0, 2).join(' ')))].sort();
}

/** The licence files in a crate's folder and in its LICENSES-style folder, as text. */
export function licenceTexts(dir) {
  const texts = [];
  for (const name of readdirSync(dir).sort()) {
    if (!LICENCE_FILE.test(name) || /\.rs$/.test(name)) continue;
    const path = join(dir, name);
    if (statSync(path).isDirectory()) {
      for (const f of readdirSync(path).sort()) if (statSync(join(path, f)).isFile()) texts.push(readFileSync(join(path, f), 'utf8'));
    } else texts.push(readFileSync(path, 'utf8'));
  }
  return texts.map((t) => t.replace(/\r\n/g, '\n').replace(/[ \t]+$/gm, '').trim()).filter(Boolean);
}

/** Gives each crate that ships no licence file the standard text of a licence it states: MIT with its authors, else Apache-2.0. */
export function fillMissing(crates) {
  const apache = crates.flatMap((c) => c.texts).find((t) => APACHE.test(t) && !/MIT License/.test(t));
  return crates.map((c) => {
    if (c.texts.length) return c;
    if (/\bMIT\b/.test(c.licence)) return { ...c, texts: [mit(c.authors || `the ${c.name} contributors`)] };
    if (/Apache-2\.0/.test(c.licence) && apache) return { ...c, texts: [apache] };
    throw new Error(`${c.name} ${c.version} (${c.licence}) has no licence file, and this has no text for that licence: add one`);
  });
}

/** The file: every crate with its licence and source, then each different text once, with the crates it covers. */
export function render(crates, fonts) {
  const texts = new Map();
  for (const c of [...crates, ...fonts]) {
    for (const t of c.texts) texts.set(t, [...(texts.get(t) ?? []), `${c.name} ${c.version}`.trim()]);
  }
  const out = [
    'Third-party notices for Logbook',
    '',
    'Logbook is made with the open-source software and fonts below. Their licence texts follow the list.',
    'Logbook itself is under the MIT License: https://github.com/etiennedelange/logbook/blob/main/LICENSE',
    '',
    ...[...fonts, ...crates].map((c) => `- ${`${c.name} ${c.version}`.trim()} (${c.licence})${c.url ? ` ${c.url}` : ''}`),
  ];
  for (const [text, names] of texts) out.push('', RULE, names.join(', '), RULE, '', text);
  return `${out.join('\n')}\n`;
}

function main() {
  const tree = cargo('tree', '--locked', '-p', 'logbook', '--target', TARGET, '-e', 'normal,no-proc-macro', '--prefix', 'none');
  const { packages } = JSON.parse(cargo('metadata', '--locked', '--format-version', '1', '--filter-platform', TARGET));
  const byId = new Map(packages.map((p) => [`${p.name} v${p.version}`, p]));
  const crates = parseTree(tree).map((id) => {
    const p = byId.get(id);
    if (!p) throw new Error(`${id} is in cargo tree but not in cargo metadata`);
    if (!p.license && !p.license_file) throw new Error(`${id} states no licence: check it before shipping it`);
    const dir = dirname(p.manifest_path);
    return { name: p.name, version: p.version, licence: p.license ?? 'see its licence file', url: p.repository, authors: p.authors.join(', '), texts: licenceTexts(dir) };
  });
  const fontDir = join(root, 'app', 'assets', 'fonts');
  const fonts = [['IBM Plex Sans', 'OFL-IBMPlex.txt'], ['JetBrains Mono', 'OFL-JetBrainsMono.txt']].map(([name, file]) => {
    if (!existsSync(join(fontDir, file))) throw new Error(`${file} is missing from app/assets/fonts`);
    return { name, version: '', licence: 'OFL-1.1', texts: [readFileSync(join(fontDir, file), 'utf8').replace(/\r\n/g, '\n').trim()] };
  });
  const file = join(root, 'app', 'THIRD_PARTY_NOTICES.txt');
  const text = render(fillMissing(crates), fonts);
  if (argv.includes('--check')) {
    if (existsSync(file) && readFileSync(file, 'utf8').replace(/\r\n/g, '\n') === text) return;
    console.error('app/THIRD_PARTY_NOTICES.txt is out of date: run `pnpm notices` and commit it.');
    process.exit(1);
  }
  writeFileSync(file, text);
  const bare = crates.filter((c) => !c.texts.length);
  console.log(`app/THIRD_PARTY_NOTICES.txt: ${crates.length} crates, ${fonts.length} fonts, ${bare.length} crates given the standard text.`);
  const licences = [...new Set(crates.map((c) => c.licence))].sort();
  console.log(`Licences: ${licences.join(' | ')}`);
}

if (argv[1] && import.meta.url === pathToFileURL(resolve(argv[1])).href) main();
