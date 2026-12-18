// usage: node cdp.mjs "<title regex>" <jsfile|-e code> [screenshot.png]
import fs from 'fs';
const [,, titleRe, src, shot] = process.argv;
const list = await (await fetch('http://127.0.0.1:8080/json')).json();
const t = list.find(p => new RegExp(titleRe).test(p.title) || new RegExp(titleRe).test(p.url));
if (!t) { console.log('no target', list.map(p => p.title)); process.exit(1); }
const code = src === '-e' ? process.argv[4] : (src ? fs.readFileSync(src, 'utf8') : '1');
const ws = new WebSocket(t.webSocketDebuggerUrl);
let id = 0; const pend = {};
const send = (method, params = {}) => new Promise(r => { const i = ++id; pend[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && pend[m.id]) pend[m.id](m); };
ws.onopen = async () => {
  if (code && src) {
    const r = await send('Runtime.evaluate', { expression: code, awaitPromise: true, returnByValue: true });
    const v = r.result?.result?.value ?? r.result?.exceptionDetails ?? r;
    console.log(typeof v === 'string' ? v : JSON.stringify(v, null, 1));
  }
  const out = src === '-e' ? process.argv[5] : shot;
  if (out) {
    const s = await send('Page.captureScreenshot', { format: 'png' });
    fs.writeFileSync(out, Buffer.from(s.result.data, 'base64'));
    console.log('shot', out);
  }
  ws.close(); process.exit(0);
};
