async function refresh() {
  const data = await chrome.storage.local.get(['count']);
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  document.getElementById('status').textContent =
    `count=${data.count ?? 0} | tab=${tab?.url ?? 'none'}`;
}

document.getElementById('inc').addEventListener('click', async () => {
  const data = await chrome.storage.local.get(['count']);
  await chrome.storage.local.set({ count: (data.count ?? 0) + 1 });
  await refresh();
});

refresh();
