import fs from 'node:fs';
import path from 'node:path';
import { chromium } from 'playwright';

const args = process.argv.slice(2);
const smokeOnly = args.includes('--smoke');
const cdpEndpoint = process.env.SYLPHID_CDP_URL || null;
const outDir = path.resolve('tests/compat/artifacts');
fs.mkdirSync(outDir, { recursive: true });

const sitesData = JSON.parse(fs.readFileSync(path.resolve('tests/compat/sites-100.json'), 'utf8'));
const sites = smokeOnly ? sitesData.sites.slice(0, 5) : sitesData.sites;

async function main() {
  const browser = cdpEndpoint
    ? await chromium.connectOverCDP(cdpEndpoint)
    : await chromium.launch({ headless: true });

  const results = [];
  const context = browser.contexts()[0] ?? (await browser.newContext({ viewport: { width: 1280, height: 800 } }));

  for (const site of sites) {
    const page = await context.newPage();
    const started = Date.now();
    try {
      const response = await page.goto(site.url, { waitUntil: 'domcontentloaded', timeout: 25000 });
      const title = await page.title();
      const status = response ? response.status() : 0;
      const screenshotPath = path.join(outDir, `${String(site.id).padStart(3, '0')}-${site.name.toLowerCase().replace(/[^a-z0-9]+/g, '-')}.png`);
      await page.screenshot({ path: screenshotPath, fullPage: false });
      results.push({ id: site.id, name: site.name, url: site.url, status, title, ms: Date.now() - started, ok: status > 0 && status < 500 });
    } catch (err) {
      results.push({ id: site.id, name: site.name, url: site.url, status: 0, error: String(err), ms: Date.now() - started, ok: false });
    } finally {
      await page.close();
    }
  }

  const reportPath = path.join(outDir, 'compat-report.json');
  fs.writeFileSync(reportPath, JSON.stringify({ generatedAt: new Date().toISOString(), total: results.length, passed: results.filter((r) => r.ok).length, results }, null, 2));
  await browser.close();

  const failed = results.filter((r) => !r.ok);
  console.log(`Compat run complete: ${results.length - failed.length}/${results.length} passed.`);
  if (failed.length > 0) {
    console.error('Failed sites:', failed.map((f) => `${f.name} (${f.url}): ${f.error || f.status}`));
    process.exitCode = 1;
  }
}

main();
