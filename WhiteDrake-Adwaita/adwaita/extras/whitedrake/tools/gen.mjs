// Download Steam web CSS, find blue colors, emit grayscale overrides.
import fs from 'fs';
const CLIENT = !!process.env.CLIENT;
const { urls, inline } = CLIENT ? { urls: [], inline: JSON.parse(fs.readFileSync('clientcss.json', 'utf8')) } : JSON.parse(fs.readFileSync('cssurls.json', 'utf8'));
fs.mkdirSync('css', { recursive: true });
const texts = [...inline];
for (const u of urls) {
  const f = 'css/' + (await import('crypto')).createHash('md5').update(u).digest('hex') + '.css';
  let t;
  if (fs.existsSync(f)) t = fs.readFileSync(f, 'utf8');
  else { try { t = await (await fetch(u)).text(); fs.writeFileSync(f, t); } catch { console.error('dl fail', u); continue; } }
  texts.push(t);
}

const clamp = v => Math.max(0, Math.min(255, Math.round(v)));
function isBlue(r, g, b) {
  const mx = Math.max(r, g, b), mn = Math.min(r, g, b);
  if (mx - mn < (CLIENT ? 6 : 14)) return false;          // already gray
  if (b < r + (CLIENT ? 5 : 8)) return false;             // not blue dominant
  return b >= g - 30;                       // blue / cyan / teal (not green)
}
function gray(r, g, b, kind) {
  let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  if (kind === 'bg') l = l < 75 ? l * (CLIENT ? 0 : 0.25) : l * 0.6;   // OLED: fonds sombres -> quasi noir, accents -> gris
  if (kind === 'grad') l = CLIENT && l < 75 ? 0 : l * 0.6;                            // degrades -> gris
  return clamp(l);
}
function conv(value, kind) {
  let changed = false;
  const fix = (r, g, b, a) => {
    if (!isBlue(r, g, b)) return null;
    if (CLIENT && kind === 'bg' && 0.2126 * r + 0.7152 * g + 0.0722 * b >= 75) return null;   // client : on garde les accents/boutons
    changed = true; const v = gray(r, g, b, kind);
    return a === undefined || a === 1 ? `rgb(${v}, ${v}, ${v})` : `rgba(${v}, ${v}, ${v}, ${a})`;
  };
  let out = value.replace(/#([0-9a-f]{8}|[0-9a-f]{6}|[0-9a-f]{3,4})\b/gi, (m, h) => {
    if (h.length <= 4) h = [...h].map(c => c + c).join('');
    const r = parseInt(h.slice(0, 2), 16), g = parseInt(h.slice(2, 4), 16), b = parseInt(h.slice(4, 6), 16);
    const a = h.length === 8 ? +(parseInt(h.slice(6, 8), 16) / 255).toFixed(3) : undefined;
    return fix(r, g, b, a) ?? m;
  });
  out = out.replace(/rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)(?:\s*[,/]\s*((?:var\([^()]*\)|[\d.]+%?)))?\s*\)/gi, (m, r, g, b, a) => {
    if (a && a.startsWith('var(')) { const v = fix(+r, +g, +b, 0.5); return v ? v.replace(/, 0\.5\)$/, ', ' + a + ')') : m; }
    if (a && a.endsWith('%')) a = +a.slice(0, -1) / 100;
    return fix(+r, +g, +b, a === undefined ? undefined : +a) ?? m;
  });
  return changed ? out : null;
}
const PROPS = /^(--[\w-]+|background|background-color|background-image|border(-(top|right|bottom|left))?(-color)?|border-color|outline(-color)?|box-shadow|color|fill|stroke|text-shadow)$/i;
const kindOf = (p, v) => /^(color|fill|stroke|text-shadow)$/i.test(p) ? 'fg' : p.startsWith('--') ? 'var' : /gradient/i.test(v) ? 'grad' : 'bg';

// tiny CSS parser: returns [{sel, decls, at}]
function parse(css) {
  css = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const rules = []; let i = 0;
  function block(at) {
    while (i < css.length) {
      const open = css.indexOf('{', i), close = css.indexOf('}', i);
      if (close !== -1 && (open === -1 || close < open)) { i = close + 1; return; }
      if (open === -1) { i = css.length; return; }
      let head = css.slice(i, open); head = head.slice(head.lastIndexOf(';') + 1).trim(); i = open + 1;
      if (/^@(media|supports|layer|container)/i.test(head)) { block(head); continue; }
      if (/^@/.test(head)) { // skip @keyframes / @font-face etc.
        let d = 1; while (i < css.length && d) { if (css[i] === '{') d++; else if (css[i] === '}') d--; i++; }
        continue;
      }
      // body up to the matching brace (CSS nesting aware); nested blocks are dropped
      let d = 1, body = '', nest = 0;
      while (i < css.length && d) {
        const c = css[i++];
        if (c === '{') { d++; nest++; continue; }
        if (c === '}') { d--; if (d && nest) { nest--; body = body.replace(/[^;{}]*$/, ''); } continue; }
        if (d === 1) body += c;
      }
      rules.push({ sel: head, body, at });
    }
  }
  block(null);
  return rules;
}

const groups = new Map(); // at -> Map(sel -> Map(prop->val))
let nRules = 0;
for (const t of texts) for (const { sel, body, at } of parse(t)) {
  if (!sel || /:root|^html$/.test(sel) && false) {}
  const out = [];
  for (const d of body.split(';')) {
    const k = d.indexOf(':'); if (k < 0) continue;
    const prop = d.slice(0, k).trim(), val = d.slice(k + 1).replace(/!important/i, '').trim();
    if (!PROPS.test(prop)) continue;
    if (CLIENT && !/^(background|background-color|background-image|--[\w-]+)$/i.test(prop)) continue;   // client : fonds seulement
    const nv = conv(val, kindOf(prop, val));
    if (nv) out.push([prop, nv]);
  }
  if (!out.length) continue;
  const key = at || '';
  if (!groups.has(key)) groups.set(key, new Map());
  const g = groups.get(key);
  if (!g.has(sel)) g.set(sel, new Map());
  for (const [p, v] of out) g.get(sel).set(p, v);
  nRules++;
}
let css = '/* WhiteDrake Web : bleus de Steam (Store/Community) -> gris. Genere par gen.mjs. */\n';
const bad = sel => /:has\(|-moz-|-ms-|:-o-|::-o-|:-webkit-(?!scrollbar|autofill)/.test(sel);
const splitSel = sel => { const out = []; let d = 0, cur = ''; for (const c of sel) { if (c === '(' || c === '[') d++; if (c === ')' || c === ']') d--; if (c === ',' && !d) { out.push(cur); cur = ''; } else cur += c; } out.push(cur); return out.map(x => x.trim().replace(/\s+/g, ' ')).filter(Boolean); };
for (const [at, g] of groups) {
  const byDecl = new Map();
  for (const [sel, ps] of g) {
    const decl = [...ps].map(([p, v]) => `${p}:${v.replace(/\s*,\s*/g, ',').replace(/\s+/g, ' ')}!important`).join(';');
    for (const one of splitSel(sel)) {
      if (bad(one)) continue;
      if (/H2acnhvyOf8-|thumb/i.test(one)) continue;   // pouces des avis : on garde le bleu
      if (!byDecl.has(decl)) byDecl.set(decl, new Set());
      byDecl.get(decl).add(one);
    }
  }
  const s = [...byDecl].map(([d, sels]) => `${[...sels].join(',')}{${d}}`).join('\n') + '\n';
  css += at ? `${at}{\n${s}}\n` : s;
}
fs.writeFileSync(CLIENT ? 'WhiteDrake-Client.css' : 'WhiteDrake-Web.css', css);
console.log('rules', nRules, 'bytes', css.length);
