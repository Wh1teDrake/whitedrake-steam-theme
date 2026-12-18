// Visit pages in the Steam client and collect stylesheet URLs + inline <style> text
import fs from 'fs';
const pages = process.argv.slice(2);
const sleep = ms => new Promise(r => setTimeout(r, ms));
async function evalIn(pred, expr) {
  const list = await (await fetch('http://127.0.0.1:8080/json')).json();
  const t = list.find(pred);
  if (!t) return null;
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await new Promise(r => ws.onopen = r);
  const res = await new Promise(r => { ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id === 1) r(m); }; ws.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression: expr, returnByValue: true, awaitPromise: true } })); });
  ws.close();
  return res.result?.result?.value;
}
const css = new Set(); const inline = [];
for (const url of pages) {
  await evalIn(t => t.title === 'SharedJSContext', `SteamClient.URL.ExecuteSteamURL('steam://openurl/${url}')`);
  let got = null;
  for (let i = 0; i < 20 && !got; i++) {
    await sleep(1000);
    got = await evalIn(t => t.url.split('#')[0].replace(/\/$/, '') === url.replace(/\/$/, '') || t.url.startsWith(url),
      `document.readyState==='complete' ? JSON.stringify({l:[...document.querySelectorAll('link[rel=stylesheet]')].map(x=>x.href), s:[...document.querySelectorAll('style')].filter(x=>!/millennium|adwaita/i.test(x.id+x.textContent.slice(0,300))).map(x=>x.textContent)}) : null`);
  }
  if (!got) { console.log('FAIL', url); continue; }
  const { l, s } = JSON.parse(got);
  l.forEach(h => css.add(h)); inline.push(...s);
  console.log('OK', url, l.length, 'links', s.length, 'inline');
}
fs.writeFileSync('cssurls.json', JSON.stringify({ urls: [...css], inline }, null, 1));
console.log('total', css.size);
