// Profils : seuls les themes de profil Midnight et Dark Mode sont passes en noir.
// Les autres profils restent comme Steam les fait. Usage : node guard.mjs fichier.css... (relancable sans doublon)
import fs from 'fs';
const B = 'body.profile_page:not(.DarkModeTheme,.MidnightTheme)';
const G = `:not(:where(${B},${B} *,html:has(>${B})))`;

const guard = sel => {
  if (sel.includes(G)) return sel;
  const m = sel.match(/::|:(before|after)\b/);          // le :not va avant un pseudo-element
  const i = m ? m.index : sel.length;
  const head = sel.slice(0, i);
  return head + (/[\s>+~]$/.test(head) || !head ? '*' : '') + G + sel.slice(i);
};
const split = s => { const out = []; let d = 0, cur = ''; for (const c of s) { if (c === '(' || c === '[') d++; if (c === ')' || c === ']') d--; if (c === ',' && !d) { out.push(cur); cur = ''; } else cur += c; } out.push(cur); return out; };

for (const file of process.argv.slice(2)) {
  const css = fs.readFileSync(file, 'utf8');
  let out = '', buf = '', i = 0, q = null;
  const skip = [];                                      // pile : dans @keyframes / une regle -> pas de selecteur
  while (i < css.length) {
    if (!q && css.startsWith('/*', i)) { const e = css.indexOf('*/', i + 2) + 2; buf += css.slice(i, e); i = e; continue; }
    const c = css[i++];
    if (q) { buf += c; if (c === '\\') buf += css[i++]; else if (c === q) q = null; continue; }
    if (c === '"' || c === "'") { q = c; buf += c; continue; }
    if (c === '{') {
      const [, lead, head] = buf.match(/^((?:\s|\/\*[\s\S]*?\*\/)*)([\s\S]*?)\s*$/);
      const inside = skip.at(-1);
      if (!inside && !head.startsWith('@')) { out += lead + split(head).map(s => guard(s.trim())).join(',') + '{'; skip.push(true); }
      else { out += buf + '{'; skip.push(inside || !/^@(media|supports|layer|container)/.test(head)); }
      buf = ''; continue;
    }
    if (c === '}') { out += buf + '}'; buf = ''; skip.pop(); continue; }
    if (c === ';' && !skip.at(-1)) { out += buf + ';'; buf = ''; continue; }
    buf += c;
  }
  fs.writeFileSync(file, out + buf);
}
