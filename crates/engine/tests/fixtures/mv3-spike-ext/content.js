(async () => {
  const badge = document.createElement('div');
  badge.id = 'sylphid-mv3-spike-badge';
  badge.style.cssText =
    'position:fixed;top:12px;right:12px;z-index:2147483647;padding:8px 12px;' +
    'background:#0f766e;color:#fff;font:12px/1.4 monospace;border-radius:8px;' +
    'box-shadow:0 4px 12px rgba(0,0,0,0.35);';
  badge.textContent = 'MV3 Content Script: checking service worker...';
  document.body.appendChild(badge);

  try {
    const res = await chrome.runtime.sendMessage({ type: 'ping' });
    badge.textContent =
      `MV3 OK | SW=${res?.swOk} | storage.count=${res?.count} | tabs=${res?.tabCount} (${res?.activeTabUrl})`;
  } catch (err) {
    badge.style.background = '#b91c1c';
    badge.textContent = `MV3 ERROR: ${err}`;
  }
})();
