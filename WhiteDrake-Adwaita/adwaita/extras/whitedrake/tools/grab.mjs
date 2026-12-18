// grab all same-origin css + inline styles from a client window
import fs from 'fs';
const [,, titleRe, out] = process.argv;
const list = await (await fetch('http://127.0.0.1:8080/json')).json();
const t = list.find(p => new RegExp(titleRe).test(p.title));
const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r);
const expr = `(async()=>{const o=[];for(const l of document.querySelectorAll('link[rel=stylesheet]')){if(!/steamloopback/.test(l.href))continue;try{o.push(await (await fetch(l.href)).text())}catch(e){}}for(const s of document.querySelectorAll('style'))o.push(s.textContent);return JSON.stringify(o)})()`;
const v = await new Promise(r => { ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id === 1) r(m.result.result.value); }; ws.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression: expr, awaitPromise: true, returnByValue: true } })); });
const arr = JSON.parse(v); let prev = fs.existsSync(out) ? JSON.parse(fs.readFileSync(out)) : [];
fs.writeFileSync(out, JSON.stringify([...new Set([...prev, ...arr])]));
console.log(t.title, arr.length, 'sheets', arr.reduce((a, b) => a + b.length, 0), 'chars'); ws.close(); process.exit(0);
