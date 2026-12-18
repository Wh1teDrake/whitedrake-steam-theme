(() => {
  const isBlue = (s) => {
    const m = [...s.matchAll(/rgba?\(([\d.]+),\s*([\d.]+),\s*([\d.]+)(?:,\s*([\d.]+))?\)/g)];
    return m.some(([, r, g, b, a]) => {
      r = +r; g = +g; b = +b; a = a === undefined ? 1 : +a;
      if (a < 0.05) return false;
      const mx = Math.max(r, g, b), mn = Math.min(r, g, b);
      if (mx - mn < 18) return false;           // grayish
      if (b < r + 10) return false;              // not blue/teal dominant
      return b >= g - 25;                        // blue or cyan-ish (not green)
    });
  };
  const out = new Map();
  for (const e of document.querySelectorAll('body *')) {
    const r = e.getBoundingClientRect();
    if (r.width < 4 || r.height < 4) continue;
    const s = getComputedStyle(e);
    const hits = [];
    if (isBlue(s.backgroundColor)) hits.push('bg ' + s.backgroundColor);
    if (s.backgroundImage.includes('gradient') && isBlue(s.backgroundImage)) hits.push('grad ' + s.backgroundImage.slice(0, 90));
    if (isBlue(s.borderTopColor) && parseFloat(s.borderTopWidth) > 0) hits.push('border ' + s.borderTopColor);
    if (s.boxShadow !== 'none' && isBlue(s.boxShadow)) hits.push('shadow');
    for (const ps of ['::before','::after']) { const p = getComputedStyle(e, ps); if (p.content !== 'none' && (isBlue(p.backgroundColor) || isBlue(p.backgroundImage) || (isBlue(p.borderTopColor) && parseFloat(p.borderTopWidth) > 0))) hits.push(ps + ' ' + p.backgroundColor + ' ' + p.backgroundImage.slice(0, 60)); }
    if (s.backgroundImage.includes('url(') && r.width > 200 && r.height > 40) hits.push('IMG ' + s.backgroundImage.slice(0, 110));
    if (!hits.length) continue;
    const key = e.tagName.toLowerCase() + (e.id ? '#' + e.id : '') + '.' + [...e.classList].join('.');
    if (!out.has(key)) out.set(key, hits.join(' | ') + ` [${Math.round(r.width)}x${Math.round(r.height)}]`);
  }
  const styles = [...document.querySelectorAll('style,link[rel=stylesheet]')].map(x => x.id || x.href || '').filter(x => /millen|adwaita|whitedrake/i.test(x));
  return JSON.stringify({ url: location.href, injected: styles.length, n: out.size, items: [...out].slice(0, 80) }, null, 1);
})()
