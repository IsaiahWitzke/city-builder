#!/usr/bin/env python3
"""Writes <doc>.html next to a Markdown doc. The page renders the Markdown with marked and KaTeX in
the browser. Symbols in formulas show their meaning on hover; the meanings come from the doc's
"Notation" section (tables whose first column holds $...$ symbols).

Usage: python3 docs/tools/math_doc_html.py docs/tech/simulation-core/economy-math.md
"""

import html
import json
import sys
from pathlib import Path

TEMPLATE = r"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>__TITLE__</title>
<link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.css">
<script src="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.js"></script>
<script src="https://cdn.jsdelivr.net/npm/marked@12.0.2/marked.min.js"></script>
<style>
  :root { --ink: #22252b; --muted: #6b7280; --line: #e5e7eb; --accent: #2563eb; --hl: #fde68a; }
  body { margin: 0; font: 16px/1.6 -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; color: var(--ink); }
  main { max-width: 860px; margin: 0 auto; padding: 32px 24px 120px; }
  body.with-panel main { margin-right: 400px; margin-left: max(24px, calc(50vw - 640px)); }
  h1 { font-size: 30px; margin-bottom: 4px; }
  h2 { margin-top: 40px; padding-bottom: 4px; border-bottom: 1px solid var(--line); }
  h3 { margin-top: 28px; }
  table { border-collapse: collapse; margin: 12px 0; font-size: 15px; }
  th, td { border: 1px solid var(--line); padding: 4px 10px; text-align: left; vertical-align: top; }
  th { background: #f9fafb; }
  code { background: #f3f4f6; padding: 1px 5px; border-radius: 4px; font-size: 14px; }
  .katex-display { margin: 14px 0; overflow-x: auto; overflow-y: hidden; }
  [data-sym] { cursor: help; border-radius: 3px; }
  [data-sym].hl, tr.hl { background: var(--hl); }
  #tip { position: fixed; z-index: 10; max-width: 420px; padding: 8px 12px; background: #111827; color: #f9fafb;
         border-radius: 8px; font-size: 14px; line-height: 1.45; pointer-events: none; display: none;
         box-shadow: 0 6px 20px rgba(0,0,0,.25); }
  #tip .head { font-weight: 600; margin-bottom: 2px; }
  #tip .shape { color: #9ca3af; }
  #panel { position: fixed; top: 0; right: 0; width: 370px; height: 100vh; overflow-y: auto; box-sizing: border-box;
           padding: 16px; border-left: 1px solid var(--line); background: #fcfcfd; font-size: 13px; display: none; }
  body.with-panel #panel { display: block; }
  #panel h4 { margin: 0 0 8px; font-size: 14px; }
  #panel table { font-size: 13px; margin: 0 0 12px; }
  #panel td, #panel th { padding: 2px 6px; }
  #toggle { position: fixed; bottom: 16px; right: 16px; z-index: 11; padding: 6px 12px; border: 1px solid var(--line);
            border-radius: 8px; background: white; cursor: pointer; font-size: 13px; }
  .hint { color: var(--muted); font-size: 14px; }
</style>
</head>
<body class="with-panel">
<main id="doc"></main>
<aside id="panel"><h4>Symbols</h4></aside>
<button id="toggle">Symbols panel</button>
<div id="tip"></div>
<script>
const SOURCE = __MARKDOWN__;

function matchBrace(s, open) {
  let depth = 0;
  for (let i = open; i < s.length; i++) {
    if (s[i] === '{') depth++;
    else if (s[i] === '}' && --depth === 0) return i;
  }
  return s.length - 1;
}

function keyOf(tex) {
  if (/\\top/.test(tex)) return 'top';
  if (/\\mathbf\{1\}/.test(tex)) return 'one';
  let m = tex.match(/^\s*\\mathrm\{(\w+)\}/);
  if (m) return 'm-' + m[1];
  m = tex.match(/^\s*\\([A-Za-z]+)/);
  if (m) return 'c-' + m[1];
  m = tex.match(/^\s*([A-Za-z])\^\*/);
  if (m) return m[1] + '*';
  m = tex.match(/^\s*([A-Za-z])(?![A-Za-z])/);
  return m ? m[1] : null;
}

function notationRows(md) {
  const lines = md.split('\n');
  const start = lines.findIndex(l => /^##\s.*Notation/.test(l));
  const rows = [];
  if (start < 0) return rows;
  for (let i = start + 1; i < lines.length && !/^##\s/.test(lines[i]); i++) {
    const line = lines[i];
    const separator = l => /^\|\s*-/.test(l || '');
    if (!/^\|/.test(line) || separator(line) || separator(lines[i + 1])) continue;
    const first = line.split('|')[1] || '';
    const keys = [...first.matchAll(/\$([^$]+)\$/g)].map(m => keyOf(m[1])).filter(Boolean);
    rows.push(keys);
  }
  return rows;
}

const ROWS = notationRows(SOURCE);
const KEYS = new Set(ROWS.flat());

function tag(key, body) { return `{\\htmlData{sym=${key}}{${body}}}`; }

function wrapSymbols(tex) {
  let out = '', i = 0;
  while (i < tex.length) {
    const ch = tex[i];
    if (ch === '\\') {
      let j = i + 1;
      while (j < tex.length && /[A-Za-z]/.test(tex[j])) j++;
      if (j === i + 1) { out += tex.slice(i, i + 2); i += 2; continue; }
      const name = tex.slice(i + 1, j);
      if (['text', 'mathrm', 'mathbf', 'operatorname'].includes(name) && tex[j] === '{') {
        const end = matchBrace(tex, j);
        const arg = tex.slice(j + 1, end);
        const piece = tex.slice(i, end + 1);
        const key = name === 'mathbf' && arg === '1' ? 'one' : name === 'mathrm' ? 'm-' + arg : null;
        out += key && KEYS.has(key) ? tag(key, piece) : piece;
        i = end + 1;
        continue;
      }
      const key = name === 'top' ? 'top' : 'c-' + name;
      out += KEYS.has(key) ? tag(key, '\\' + name) : '\\' + name;
      i = j;
      continue;
    }
    if (/[A-Za-z]/.test(ch)) {
      let j = i;
      while (j < tex.length && /[A-Za-z]/.test(tex[j])) j++;
      const run = tex.slice(i, j);
      if (run.length === 1 && tex.slice(j, j + 2) === '^*' && KEYS.has(run + '*')) {
        out += tag(run + '*', run + '^*');
        i = j + 2;
        continue;
      }
      out += run.length === 1 && KEYS.has(run) ? tag(run, run) : run;
      i = j;
      continue;
    }
    out += ch;
    i++;
  }
  return out;
}

function render() {
  const maths = [];
  let src = SOURCE.replace(/\$\$([\s\S]+?)\$\$/g, (_, tex) => {
    maths.push([tex, true]);
    return `\n<div class="math" data-i="${maths.length - 1}"></div>\n`;
  });
  src = src.replace(/\$([^$\n]+?)\$/g, (_, tex) => {
    maths.push([tex, false]);
    return `<span class="math" data-i="${maths.length - 1}"></span>`;
  });
  const doc = document.getElementById('doc');
  doc.innerHTML = marked.parse(src);
  const options = { throwOnError: false, strict: false, trust: ctx => ctx.command === '\\htmlData' };
  doc.querySelectorAll('.math').forEach(el => {
    const [tex, display] = maths[+el.dataset.i];
    el.innerHTML = katex.renderToString(wrapSymbols(tex), { ...options, displayMode: display });
  });
  const h1 = doc.querySelector('h1');
  if (h1) h1.insertAdjacentHTML('afterend', '<p class="hint">Hover over a symbol to see what it means. The panel on the right lists all symbols.</p>');
}

function notationTrs() {
  const heading = [...document.querySelectorAll('#doc h2')].find(h => /Notation/.test(h.textContent));
  const trs = [];
  for (let el = heading && heading.nextElementSibling; el && el.tagName !== 'H2'; el = el.nextElementSibling) {
    if (el.tagName === 'TABLE') trs.push(...el.querySelectorAll('tbody tr'));
  }
  return trs;
}

render();

const ROW_OF = {};
const trs = notationTrs();
trs.forEach((tr, n) => (ROWS[n] || []).forEach(key => { ROW_OF[key] ??= tr; tr.dataset.rowKeys = (tr.dataset.rowKeys || '') + ' ' + key; }));

const panel = document.getElementById('panel');
const heading = [...document.querySelectorAll('#doc h2')].find(h => /Notation/.test(h.textContent));
for (let el = heading && heading.nextElementSibling; el && el.tagName !== 'H2'; el = el.nextElementSibling) {
  if (el.tagName === 'TABLE') panel.appendChild(el.cloneNode(true));
}

const tip = document.getElementById('tip');
function highlight(key, on) {
  document.querySelectorAll(`[data-sym="${key}"]`).forEach(e => e.classList.toggle('hl', on));
  document.querySelectorAll('tr[data-row-keys]').forEach(tr => {
    if (tr.dataset.rowKeys.split(' ').includes(key)) tr.classList.toggle('hl', on);
  });
}
let current = null;
document.addEventListener('mouseover', e => {
  const el = e.target.closest('[data-sym]');
  const key = el && el.dataset.sym;
  if (key === current) return;
  if (current) highlight(current, false);
  current = key;
  if (!key || !ROW_OF[key]) { tip.style.display = 'none'; return; }
  highlight(key, true);
  const cells = [...ROW_OF[key].children].map(td => td.innerHTML);
  tip.innerHTML = cells.length === 3
    ? `<div class="head">${cells[0]} <span class="shape">· ${cells[1]}</span></div>${cells[2]}`
    : `<div class="head">${cells[0]}</div>${cells.slice(1).join(' · ')}`;
  tip.style.display = 'block';
});
document.addEventListener('mousemove', e => {
  if (tip.style.display !== 'block') return;
  const x = Math.min(e.clientX + 14, window.innerWidth - tip.offsetWidth - 8);
  const y = e.clientY + 18 + tip.offsetHeight > window.innerHeight ? e.clientY - tip.offsetHeight - 12 : e.clientY + 18;
  tip.style.left = x + 'px';
  tip.style.top = y + 'px';
});
document.getElementById('toggle').onclick = () => document.body.classList.toggle('with-panel');
</script>
</body>
</html>
"""


def main() -> None:
    source = Path(sys.argv[1])
    markdown = source.read_text(encoding="utf-8")
    title = next((line[2:].strip() for line in markdown.splitlines() if line.startswith("# ")), source.stem)
    embedded = json.dumps(markdown).replace("</", "<\\/")
    page = TEMPLATE.replace("__TITLE__", html.escape(title)).replace("__MARKDOWN__", embedded)
    target = source.with_suffix(".html")
    target.write_text(page, encoding="utf-8")
    print(target)


if __name__ == "__main__":
    main()
