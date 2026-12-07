// Baut aus den Handbuch-Kapiteln (*.md in diesem Ordner) eine einzelne HTML-Seite
// zum Lesen im Browser. Die Kapitel selbst bleiben die Quelle, das Programm zeigt
// sie über ManualModal.tsx an.
//
// Aufruf:  node src/components/workflow/manual/seite-bauen.mjs [Ausgabe.html] [--extra <Ordner> "<Hinweis>"]
// --extra nimmt Kapitel aus einem weiteren Ordner dazu (z. B. aus einem anderen
// Zweig) und setzt den Hinweis über jedes dieser Kapitel.
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
let out = join(process.cwd(), 'handbuch.html');
const sources = [{ dir: here, note: '' }];
for (let i = 0; i < args.length; i++) {
  if (args[i] === '--extra') {
    sources.push({ dir: args[i + 1], note: args[i + 2] ?? '' });
    i += 2;
  } else {
    out = args[i];
  }
}

// same order as in the program
const modal = readFileSync(join(here, '..', 'ManualModal.tsx'), 'utf8');
const order = [...(modal.match(/const ORDER = \[([\s\S]*?)\];/)?.[1] ?? '').matchAll(/'([^']+)'/g)].map((m) => m[1]);
const rank = (id) => (order.indexOf(id) < 0 ? order.length : order.indexOf(id));

const chapters = [];
for (const { dir, note } of sources) {
  for (const file of readdirSync(dir).filter((f) => f.endsWith('.md'))) {
    const id = file.replace(/\.md$/, '');
    if (chapters.some((c) => c.id === id)) continue;
    chapters.push({ id, note, text: readFileSync(join(dir, file), 'utf8') });
  }
}
chapters.sort((a, b) => rank(a.id) - rank(b.id) || a.id.localeCompare(b.id));

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const inline = (text) =>
  text
    .split(/(\*\*[^*]+\*\*|`[^`]+`|\[[^\]]+\]\(#[a-z0-9-]+\))/g)
    .map((p) => {
      const link = p.match(/^\[([^\]]+)\]\(#([a-z0-9-]+)\)$/);
      if (link) return `<a href="#${link[2]}">${esc(link[1])}</a>`;
      if (p.startsWith('**') && p.endsWith('**') && p.length > 4) return `<strong>${esc(p.slice(2, -2))}</strong>`;
      if (p.startsWith('`') && p.endsWith('`') && p.length > 2) return `<code>${esc(p.slice(1, -1))}</code>`;
      return esc(p);
    })
    .join('');

const titleOf = (md) => md.split('\n')[0].replace(/^#\s*/, '').trim();

function render(md) {
  const lines = md.split('\n');
  const html = [];
  let i = 1; // the first line is the chapter title
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim()) {
      i++;
    } else if (line.startsWith('#')) {
      html.push(`<h3>${inline(line.replace(/^#+\s*/, ''))}</h3>`);
      i++;
    } else if (line.startsWith('|')) {
      const rows = [];
      while (i < lines.length && lines[i].startsWith('|')) {
        if (!/^\|[-\s|]+\|$/.test(lines[i].trim()))
          rows.push(
            lines[i]
              .trim()
              .slice(1, -1)
              .split('|')
              .map((c) => c.trim()),
          );
        i++;
      }
      const [head, ...body] = rows;
      html.push(
        `<div class="tabelle"><table><thead><tr>${head.map((c) => `<th>${inline(c)}</th>`).join('')}</tr></thead><tbody>${body
          .map((r) => `<tr>${r.map((c) => `<td>${inline(c)}</td>`).join('')}</tr>`)
          .join('')}</tbody></table></div>`,
      );
    } else if (/^(- |\d+\. )/.test(line)) {
      const tag = /^\d+\. /.test(line) ? 'ol' : 'ul';
      const items = [];
      while (i < lines.length && /^(- |\d+\. )/.test(lines[i])) {
        items.push(lines[i].replace(/^(- |\d+\. )/, ''));
        i++;
      }
      html.push(`<${tag}>${items.map((it) => `<li>${inline(it)}</li>`).join('')}</${tag}>`);
    } else {
      const para = [];
      while (i < lines.length && lines[i].trim() && !/^(#|\||- |\d+\. )/.test(lines[i])) {
        para.push(lines[i]);
        i++;
      }
      html.push(`<p>${inline(para.join(' '))}</p>`);
    }
  }
  return html.join('\n');
}

const nav = chapters
  .map((c, n) => `<li><a href="#${c.id}"><span class="nr">${n + 1}</span>${esc(titleOf(c.text))}</a></li>`)
  .join('\n');
const body = chapters
  .map(
    (c, n) => `<section id="${c.id}">
<h2><span class="nr">${n + 1}</span>${esc(titleOf(c.text))}</h2>
${c.note ? `<p class="hinweis">${esc(c.note)}</p>` : ''}
${render(c.text)}
</section>`,
  )
  .join('\n');

const page = `<!DOCTYPE html>
<html lang="de">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Raw-o-mat Handbuch</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Bitter:wght@600;700&family=Public+Sans:wght@400;600&family=JetBrains+Mono:wght@400&display=swap" rel="stylesheet">
<style>
/* Layout: feste Kapitelliste links, eine Lesespalte rechts, alles auf einer Seite (Strg+F findet alles). */
:root {
  --papier: #f4f5f2;
  --flaeche: #ffffff;
  --tinte: #1d2420;
  --leise: #5c6861;
  --linie: #d5dad4;
  --akzent: #0f6a52;
  --hinweis: #fff3cf;
  --hinweis-tinte: #5a4300;
  --display: 'Bitter', Georgia, serif;
  --text: 'Public Sans', 'Segoe UI', system-ui, sans-serif;
  --mono: 'JetBrains Mono', Consolas, monospace;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme="light"]) {
    color-scheme: dark;
    --papier: #141816; --flaeche: #1c221f; --tinte: #e6ebe7; --leise: #9aa7a0;
    --linie: #323b36; --akzent: #5fd0ad; --hinweis: #3b3210; --hinweis-tinte: #f1dc94;
  }
}
:root[data-theme="dark"] {
  color-scheme: dark;
  --papier: #141816; --flaeche: #1c221f; --tinte: #e6ebe7; --leise: #9aa7a0;
  --linie: #323b36; --akzent: #5fd0ad; --hinweis: #3b3210; --hinweis-tinte: #f1dc94;
}
* { box-sizing: border-box; }
html { scroll-behavior: smooth; scroll-padding-top: 16px; }
@media (prefers-reduced-motion: reduce) { html { scroll-behavior: auto; } }
body { margin: 0; background: var(--papier); color: var(--tinte); font: 400 16px/1.6 var(--text); }
.rahmen { display: grid; grid-template-columns: 260px minmax(0, 1fr); gap: 40px; max-width: 1120px; margin: 0 auto; padding: 32px 24px 80px; }
nav { position: sticky; top: 24px; align-self: start; max-height: calc(100vh - 48px); overflow-y: auto; }
nav .marke { font: 700 22px/1.2 var(--display); margin: 0 0 4px; }
nav .stand { color: var(--leise); font-size: 13px; margin: 0 0 20px; }
nav ol { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }
nav a { display: flex; gap: 10px; padding: 6px 10px; border-radius: 6px; color: var(--tinte); text-decoration: none; font-size: 15px; }
nav a:hover, nav a:focus-visible { background: var(--flaeche); outline: none; box-shadow: inset 0 0 0 1px var(--linie); }
.nr { color: var(--akzent); font-variant-numeric: tabular-nums; min-width: 1.4em; }
main { display: flex; flex-direction: column; gap: 28px; min-width: 0; }
section { background: var(--flaeche); border: 1px solid var(--linie); border-radius: 10px; padding: 28px 32px; }
section > * { max-width: 68ch; }
section > .tabelle { max-width: 100%; }
h2 { font: 700 26px/1.25 var(--display); margin: 0 0 12px; text-wrap: balance; display: flex; gap: 12px; }
h3 { font: 600 18px/1.3 var(--display); margin: 28px 0 8px; text-wrap: balance; }
p { margin: 10px 0; }
ul, ol { margin: 10px 0; padding-left: 22px; }
li { margin: 4px 0; }
a { color: var(--akzent); }
code { font: 400 0.88em var(--mono); background: var(--papier); border: 1px solid var(--linie); border-radius: 4px; padding: 1px 5px; overflow-wrap: anywhere; }
.tabelle { overflow-x: auto; margin: 14px 0; }
table { border-collapse: collapse; font-size: 15px; }
th, td { text-align: left; vertical-align: top; padding: 7px 14px 7px 0; border-bottom: 1px solid var(--linie); }
th { font-weight: 600; color: var(--leise); border-bottom-width: 2px; }
.hinweis { background: var(--hinweis); color: var(--hinweis-tinte); border-radius: 6px; padding: 8px 12px; font-size: 14px; }
@media (max-width: 800px) {
  .rahmen { grid-template-columns: minmax(0, 1fr); gap: 20px; padding: 20px 16px 60px; }
  nav { position: static; max-height: none; }
  section { padding: 20px 18px; }
}
@media print {
  nav { display: none; }
  .rahmen { display: block; }
  section { border: 0; padding: 0; break-inside: avoid-page; margin-bottom: 24px; }
}
</style>
</head>
<body>
<div class="rahmen">
<nav aria-label="Kapitel">
<p class="marke">Raw-o-mat Handbuch</p>
<p class="stand">Stand ${new Date().toLocaleDateString('de-DE', { day: '2-digit', month: '2-digit', year: 'numeric' })} · ${chapters.length} Kapitel</p>
<ol>
${nav}
</ol>
</nav>
<main>
${body}
</main>
</div>
</body>
</html>
`;
writeFileSync(out, page);
console.log(`${chapters.length} Kapitel -> ${out}`);
