#!/usr/bin/env node
/**
 * Full-story end-to-end verification harness for Obelus.
 * Verifies the zero-upload Web WASM app in headless Chromium/Brave, checks
 * Tauri v2 least-privilege capabilities and offline CSP, and runs native IPC tests.
 */
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const WEB_DIST = path.join(ROOT, 'apps', 'web', 'dist');
const DESKTOP_DIST = path.join(ROOT, 'apps', 'desktop', 'dist');
const TAURI_CONF = path.join(ROOT, 'apps', 'desktop', 'src-tauri', 'tauri.conf.json');
const TAURI_CAPS = path.join(ROOT, 'apps', 'desktop', 'src-tauri', 'capabilities', 'default.json');
const TAURI_MANIFEST = path.join(ROOT, 'apps', 'desktop', 'src-tauri', 'Cargo.toml');

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.wasm': 'application/wasm',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.svg': 'image/svg+xml',
  '.docx': 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
  '.json': 'application/json; charset=utf-8',
};

function assert(condition, message) {
  if (!condition) {
    throw new Error(`VERIFICATION FAILED: ${message}`);
  }
}

function findBrowserBinary() {
  const candidates = [
    process.env.OBELUS_CHROME_BIN,
    '/usr/bin/brave',
    '/opt/google/chrome/chrome',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
    '/usr/bin/google-chrome',
  ].filter(Boolean);
  for (const bin of candidates) {
    if (fs.existsSync(bin)) {
      return bin;
    }
  }
  return null;
}

function startStaticServer(dir) {
  return new Promise((resolve, reject) => {
    const rootResolved = path.resolve(dir);
    const server = http.createServer((req, res) => {
      const reqUrl = new URL(req.url || '/', 'http://127.0.0.1');
      let rel = decodeURIComponent(reqUrl.pathname);
      if (rel === '/') {
        rel = '/index.html';
      }
      const target = path.resolve(rootResolved, `.${rel}`);
      if (!target.startsWith(rootResolved + path.sep) && target !== rootResolved) {
        res.writeHead(403);
        res.end('Forbidden');
        return;
      }
      if (!fs.existsSync(target) || fs.statSync(target).isDirectory()) {
        res.writeHead(404);
        res.end('Not found');
        return;
      }
      const ext = path.extname(target).toLowerCase();
      res.writeHead(200, { 'Content-Type': MIME_TYPES[ext] || 'application/octet-stream' });
      fs.createReadStream(target).pipe(res);
    });
    server.on('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const addr = server.address();
      resolve({ server, port: addr.port });
    });
  });
}

function waitForJson(url, retries = 40) {
  return new Promise((resolve, reject) => {
    const attempt = (n) => {
      http
        .get(url, (res) => {
          let data = '';
          res.on('data', (c) => (data += c));
          res.on('end', () => {
            try {
              resolve(JSON.parse(data));
            } catch (err) {
              if (n > 0) setTimeout(() => attempt(n - 1), 150);
              else reject(err);
            }
          });
        })
        .on('error', (err) => {
          if (n > 0) setTimeout(() => attempt(n - 1), 150);
          else reject(err);
        });
    };
    attempt(retries);
  });
}

async function verifyWebWasmFunnel() {
  assert(fs.existsSync(path.join(WEB_DIST, 'index.html')), 'apps/web/dist/index.html missing');
  const assetsDir = path.join(WEB_DIST, 'assets');
  const assets = fs.existsSync(assetsDir) ? fs.readdirSync(assetsDir) : [];
  assert(
    assets.some((f) => f.endsWith('.wasm')),
    'bundled obelus_core .wasm asset missing from apps/web/dist/assets',
  );
  assert(
    assets.some((f) => f.includes('pdf.worker')),
    'bundled pdf.worker asset missing from apps/web/dist/assets',
  );

  const browserBin = findBrowserBinary();
  assert(browserBin, 'No headless Chromium/Brave binary found (set OBELUS_CHROME_BIN)');

  const { server, port } = await startStaticServer(WEB_DIST);
  const origin = `http://127.0.0.1:${port}`;
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'obelus-verify-'));
  const debugPort = 9400 + Math.floor(Math.random() * 400);
  const chrome = spawn(
    browserBin,
    [
      '--headless=new',
      '--no-sandbox',
      '--disable-gpu',
      `--remote-debugging-port=${debugPort}`,
      `--user-data-dir=${tmpDir}`,
      '--window-size=1280,800',
      'about:blank',
    ],
    { stdio: 'ignore' },
  );

  let ws;
  try {
    const targets = await waitForJson(`http://127.0.0.1:${debugPort}/json/list`);
    const pageTarget = targets.find((t) => t.type === 'page');
    assert(pageTarget, 'CDP page target not found');

    ws = new WebSocket(pageTarget.webSocketDebuggerUrl);
    let seq = 1;
    const pending = new Map();
    const consoleErrors = [];
    const pageErrors = [];
    const externalRequests = [];

    await new Promise((res, rej) => {
      ws.addEventListener('open', res, { once: true });
      ws.addEventListener('error', rej, { once: true });
    });

    ws.addEventListener('message', (evt) => {
      const msg = JSON.parse(evt.data);
      if (msg.id && pending.has(msg.id)) {
        const entry = pending.get(msg.id);
        pending.delete(msg.id);
        if (msg.error) entry.reject(new Error(JSON.stringify(msg.error)));
        else entry.resolve(msg.result);
      } else if (msg.method === 'Runtime.consoleAPICalled' && msg.params.type === 'error') {
        consoleErrors.push(msg.params.args.map((a) => a.value ?? a.description).join(' '));
      } else if (msg.method === 'Runtime.exceptionThrown') {
        pageErrors.push(msg.params.exceptionDetails.text);
      } else if (msg.method === 'Network.requestWillBeSent') {
        const reqUrl = msg.params.request.url;
        if (
          !reqUrl.startsWith(origin) &&
          !reqUrl.startsWith('data:') &&
          !reqUrl.startsWith('blob:')
        ) {
          externalRequests.push(reqUrl);
        }
      }
    });

    const send = (method, params = {}) =>
      new Promise((resolve, reject) => {
        const id = seq++;
        pending.set(id, { resolve, reject });
        ws.send(JSON.stringify({ id, method, params }));
      });
    const evalJs = async (expression) => {
      const res = await send('Runtime.evaluate', {
        expression,
        awaitPromise: true,
        returnByValue: true,
      });
      if (res.exceptionDetails) {
        throw new Error(`Browser eval failed: ${JSON.stringify(res.exceptionDetails)}`);
      }
      return res.result.value;
    };
    const wait = (ms) => new Promise((r) => setTimeout(r, ms));

    await send('Runtime.enable');
    await send('Network.enable');
    await send('Page.enable');
    await send('Emulation.setDeviceMetricsOverride', {
      width: 1280,
      height: 800,
      deviceScaleFactor: 1,
      mobile: false,
    });
    await send('Page.navigate', { url: `${origin}/` });

    let docxText = '';
    for (let i = 0; i < 30; i += 1) {
      await wait(250);
      docxText = await evalJs('document.body.innerText');
      if (docxText.includes('Alex Mercer') && docxText.includes('$14,500.00')) {
        break;
      }
    }

    for (const token of [
      'Alex Mercer',
      'Jordan Vance',
      '$14,500.00',
      '$12,500.00',
      'thirty (30) days',
      'ninety (90) days',
      'shall not',
    ]) {
      assert(docxText.includes(token), `DOCX WASM output missing token: ${token}`);
    }

    await evalJs(`document.querySelector('button[aria-label*="dark theme"]').click()`);
    await wait(200);
    const darkMetrics = await evalJs(`(() => {
      const c = (r) => r ? r.top + r.height / 2 : -1;
      const buttons = [...document.querySelectorAll('header button')];
      const radar = buttons.find((b) => b.textContent.includes('Radar'))?.getBoundingClientRect();
      const exp = buttons.find((b) => b.textContent.includes('Export'))?.getBoundingClientRect();
      const theme = document.querySelector('button[aria-label*="theme"]')?.getBoundingClientRect();
      return {
        theme: document.documentElement.getAttribute('data-theme'),
        overflow: document.documentElement.scrollWidth > window.innerWidth,
        maxDelta: Math.max(Math.abs(c(radar) - c(exp)), Math.abs(c(radar) - c(theme))),
      };
    })()`);
    assert(darkMetrics.theme === 'dark', 'Dark theme did not activate');
    assert(!darkMetrics.overflow, 'Horizontal overflow detected at 1280px dark mode');
    assert(darkMetrics.maxDelta <= 1.5, `Top bar alignment delta too high: ${darkMetrics.maxDelta}px`);

    await evalJs(`[...document.querySelectorAll('header button')].find((b) => b.textContent.includes('Radar')).click()`);
    await wait(200);
    const hasRadar = await evalJs(`Boolean(document.querySelector('[data-testid="radar-popover"]'))`);
    assert(hasRadar, 'Radar popover did not open');

    await evalJs(`[...document.querySelectorAll('button')].find((b) => b.textContent.includes('Export Audit Dossier')).click()`);
    await wait(200);
    const modalText = await evalJs(`document.querySelector('[data-testid="dossier-modal"]')?.innerText || ''`);
    assert(
      modalText.includes('fde66b7c4c3f749328953ec5dd10a31b27058a5cd1613347f720125a24a75d79'),
      'Dossier modal missing baseline SHA-256 digest',
    );
    await evalJs(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
    await wait(150);
    await evalJs(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
    await wait(150);

    await evalJs(`document.querySelector('button[aria-label="Obelus open documents"]').click()`);
    await wait(200);
    await evalJs(`[...document.querySelectorAll('button')].find((b) => b.textContent.includes('Digital vs Scan PNG')).click()`);
    await wait(1600);

    await evalJs(`[...document.querySelectorAll('nav button')].find((b) => b.textContent.trim() === 'Curtain').click()`);
    await wait(250);
    assert(
      await evalJs(`Boolean(document.querySelector('[data-testid="curtain-view"]'))`),
      'Curtain view did not render',
    );

    await evalJs(`[...document.querySelectorAll('nav button')].find((b) => b.textContent.trim() === 'Heatmap').click()`);
    await wait(400);
    assert(
      await evalJs(`document.querySelectorAll('img[alt*="heatmap"]').length > 0`),
      'Heatmap overlay PNG did not render',
    );

    await send('Emulation.setDeviceMetricsOverride', {
      width: 360,
      height: 740,
      deviceScaleFactor: 1,
      mobile: true,
    });
    await wait(250);
    const mobileOverflow = await evalJs(`document.documentElement.scrollWidth > window.innerWidth`);
    assert(!mobileOverflow, 'Horizontal overflow detected at 360px mobile viewport');

    assert(consoleErrors.length === 0, `Console errors: ${consoleErrors.join(' | ')}`);
    assert(pageErrors.length === 0, `Page errors: ${pageErrors.join(' | ')}`);
    assert(
      externalRequests.length === 0,
      `Outbound external requests detected: ${externalRequests.join(', ')}`,
    );

    console.log(
      `PASS web-wasm: 0 console/page errors, 0 external requests, dark align ${darkMetrics.maxDelta}px, 1280+360px zero overflow, DOCX+Curtain+Heatmap+Radar+Dossier verified.`,
    );
  } finally {
    ws?.close();
    chrome.kill();
    server.close();
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function verifyDesktopSecurityAndNativeIpc() {
  assert(fs.existsSync(path.join(DESKTOP_DIST, 'index.html')), 'apps/desktop/dist/index.html missing');
  assert(fs.existsSync(TAURI_CONF), 'tauri.conf.json missing');
  assert(fs.existsSync(TAURI_CAPS), 'capabilities/default.json missing');

  const caps = JSON.parse(fs.readFileSync(TAURI_CAPS, 'utf8'));
  const permissions = Array.isArray(caps.permissions) ? caps.permissions : [];
  const forbidden = permissions.filter((p) => {
    const label = typeof p === 'string' ? p : JSON.stringify(p);
    return label.includes('shell:') || label.includes('fs:allow-') || label.includes('*');
  });
  assert(
    forbidden.length === 0,
    `Over-broad Tauri capability permissions detected: ${forbidden.join(', ')}`,
  );

  const conf = JSON.parse(fs.readFileSync(TAURI_CONF, 'utf8'));
  const csp = conf?.app?.security?.csp || '';
  assert(csp.includes("connect-src 'self' ipc: http://ipc.localhost"), 'Offline Tauri CSP missing');
  assert(!csp.includes('https://') && !csp.includes('http://localhost'), 'External host found in Tauri CSP');

  const res = spawnSync(
    'cargo',
    ['test', '--manifest-path', TAURI_MANIFEST],
    {
      cwd: ROOT,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
    },
  );
  if (res.status !== 0) {
    process.stderr.write(res.stdout || '');
    process.stderr.write(res.stderr || '');
    throw new Error(`Native desktop IPC test suite failed with exit ${res.status}`);
  }
  console.log('PASS desktop-tauri: least-privilege capabilities, offline CSP, and native IPC/Pro/PDF tests verified.');
}

async function main() {
  await verifyWebWasmFunnel();
  verifyDesktopSecurityAndNativeIpc();
  console.log('PASS verify-obelus: full-story verification complete.');
}

main().catch((err) => {
  console.error(err instanceof Error ? err.message : String(err));
  process.exit(1);
});
