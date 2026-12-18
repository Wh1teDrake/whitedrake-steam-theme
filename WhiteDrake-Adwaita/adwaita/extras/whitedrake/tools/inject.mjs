// usage: node inject.mjs <url-to-open> <out.png> [extra css files...]  -> opens page in Steam, injects css, screenshots, scans blues
import fs from 'fs';
const [,, url, shot, ...files] = process.argv;
const sleep = ms => new Promise(r => setTimeout(r, ms));
const css = files.map(f => fs.readFileSync(f, 'utf8')).join('\n');
async function conn(pred) {
  const list = await (await fetch('http://127.0.0.1:8080/json')).json();
  const t = list.find(pred); if (!t) return null;
  const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r);
  let id = 0; const pend = {};
  ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && pend[m.id]) pend[m.id](m); };
  const send = (method, params = {}) => new Promise(r => { const i = ++id; pend[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
  return { send, close: () => ws.close() };
}
const sj = await conn(t => t.title === 'SharedJSContext');
await sj.send('Runtime.evaluate', { expression: `SteamClient.URL.ExecuteSteamURL('steam://openurl/${url}')` }); sj.close();
let c;
for (let i = 0; i < 20; i++) { await sleep(1000); c = await conn(t => t.url.startsWith(url.replace(/\/$/, ''))); if (c) { const r = await c.send('Runtime.evaluate', { expression: 'document.readyState', returnByValue: true }); if (r.result.result.value === 'complete') break; c.close(); c = null; } }
if (!c) { console.log('page not found'); process.exit(1); }
await sleep(1500);
await c.send('Runtime.evaluate', { expression: `(()=>{let s=document.getElementById('wd-test');if(!s){s=document.createElement('style');s.id='wd-test';document.head.appendChild(s)}s.textContent=${JSON.stringify(css)};return 1})()` });
await sleep(500);
const scan = fs.readFileSync(process.env.SCAN || 'scan.js', 'utf8');
const r = await c.send('Runtime.evaluate', { expression: scan, returnByValue: true });
console.log(r.result.result.value);
const s = await c.send('Page.captureScreenshot', { format: 'png' });
fs.writeFileSync(shot, Buffer.from(s.result.data, 'base64'));
c.close(); process.exit(0);
