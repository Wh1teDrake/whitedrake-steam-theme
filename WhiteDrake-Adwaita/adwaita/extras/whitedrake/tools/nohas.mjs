// Replace every ":has( ... )" (balanced parens) by ".wd-nohas" (a class that never exists): valid CSS, no :has cost.
import fs from 'fs'; import path from 'path';
const strip = t => {
  // ":not(:has(X))" -> ".wd-nohas" (never matches); ":has(X)" -> ".wd-nohas" (never matches)
  let out = '', i = 0, n = 0;
  for (;;) {
    const m = /:not\(\s*:has\(|:has\(/g; m.lastIndex = i; const r = m.exec(t);
    if (!r) { out += t.slice(i); break; }
    out += t.slice(i, r.index) + '.wd-nohas';
    let d = r[0].startsWith(':not') ? 2 : 1, j = r.index + r[0].length;
    while (j < t.length && d) { if (t[j] === '(') d++; else if (t[j] === ')') d--; j++; }
    i = j; n++;
  }
  return [out, n];
};
const walk = d => fs.readdirSync(d, { withFileTypes: true }).flatMap(e => e.isDirectory() ? walk(path.join(d, e.name)) : e.name.endsWith('.css') ? [path.join(d, e.name)] : []);
let total = 0;
for (const root of process.argv.slice(2)) for (const f of walk(root)) { if (/whitedrake/i.test(f)) continue; const [o, n] = strip(fs.readFileSync(f, 'utf8')); if (n) { fs.writeFileSync(f, o); total += n; console.log(n, f.split('Adwaita-for-Steam')[1]); } }
console.log('total', total);
