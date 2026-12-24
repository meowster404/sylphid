chrome.runtime.onInstalled.addListener(async () => {
  await chrome.storage.local.set({ installedAt: new Date().toISOString(), count: 1 });
});

chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
  if (message && message.type === 'ping') {
    (async () => {
      const data = await chrome.storage.local.get(['installedAt', 'count']);
      const tabs = await chrome.tabs.query({ active: true, currentWindow: true });
      const activeUrl = tabs && tabs[0] ? tabs[0].url : 'unknown';
      sendResponse({
        swOk: true,
        count: data.count ?? 0,
        installedAt: data.installedAt ?? null,
        activeTabUrl: activeUrl,
        tabCount: tabs.length
      });
    })();
    return true;
  }
  return false;
});
