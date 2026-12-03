// Windows only. node docs/webview-smoke.cjs <verification node_modules> <cargo test executable> [--dev] [--kubernetes-disabled]
const assert = require("node:assert/strict");
const { execFile, spawn } = require("node:child_process");
const fs = require("node:fs/promises");
const { createRequire } = require("node:module");
const net = require("node:net");
const os = require("node:os");
const path = require("node:path");
const { setTimeout: delay } = require("node:timers/promises");
const { promisify } = require("node:util");

const pickerTitle = "Tracelyn WebView picker fixture";

function cancelFixturePicker(pid) {
  assert(Number.isInteger(pid) && pid > 0);
  const command = `
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
public static class FixturePicker {
    private delegate bool Enumerate(IntPtr window, IntPtr unused);
    [DllImport("user32.dll")] private static extern bool EnumWindows(Enumerate callback, IntPtr unused);
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetWindowText(IntPtr window, StringBuilder text, int limit);
    [DllImport("user32.dll")] private static extern bool PostMessage(IntPtr window, uint message, IntPtr wparam, IntPtr lparam);
    public static bool Cancel(uint fixturePid) {
        bool closed = false;
        for (int attempt = 0; attempt < 50 && !closed; attempt++) {
            EnumWindows(delegate (IntPtr window, IntPtr unused) {
                uint pid;
                GetWindowThreadProcessId(window, out pid);
                if (pid != fixturePid) return true;
                StringBuilder title = new StringBuilder(128);
                GetWindowText(window, title, title.Capacity);
                if (title.ToString() != "${pickerTitle}") return true;
                closed = PostMessage(window, 0x0010, IntPtr.Zero, IntPtr.Zero);
                return false;
            }, IntPtr.Zero);
            if (!closed) Thread.Sleep(100);
        }
        return closed;
    }
}
'@
if (-not [FixturePicker]::Cancel(${pid})) { throw 'The fixture file dialog did not open' }
`;
  return promisify(execFile)("powershell.exe", ["-NoProfile", "-Command", command], { windowsHide: true, timeout: 10_000 });
}

async function getPort() {
  const socket = net.createServer();
  await new Promise((resolve, reject) => {
    socket.once("error", reject);
    socket.listen(0, "127.0.0.1", resolve);
  });
  const { port } = socket.address();
  await new Promise((resolve, reject) => socket.close((error) => error ? reject(error) : resolve()));
  return port;
}

async function run() {
  const [modules, executable, ...modes] = process.argv.slice(2);
  const { chromium } = createRequire(path.resolve(modules, "package.json"))("playwright");
  const dev = modes.includes("--dev");
  const kubernetesDisabled = modes.includes("--kubernetes-disabled");
  const origin = dev ? "http://localhost:1420" : "http://tauri.localhost";
  const temp = await fs.realpath(os.tmpdir());
  const fixture = await fs.mkdtemp(path.join(temp, "tracelyn-webview-"));
  const port = await getPort();
  const cdp = `http://127.0.0.1:${port}`;
  const child = spawn(path.resolve(executable), ["webview::smoke::native_webview_fixture", "--ignored", "--exact"], {
    windowsHide: true,
    env: {
      ...process.env,
      TRACELYN_WEBVIEW_FIXTURE: fixture,
      TRACELYN_WEBVIEW_PORT: String(port),
      TRACELYN_WEBVIEW_KUBERNETES: kubernetesDisabled ? "disabled" : "enabled",
    },
    stdio: ["ignore", "inherit", "inherit"],
  });
  let spawnError;
  child.on("error", (error) => { spawnError = error; });
  const exited = new Promise((resolve) => child.once("close", resolve));
  try {
    const deadline = Date.now() + 20_000;
    while (true) {
      if (spawnError) throw spawnError;
      assert.equal(child.exitCode, null, "The WebView fixture exited before startup");
      if (await fetch(`${cdp}/json/version`).then((response) => response.ok, () => false)) break;
      assert(Date.now() < deadline, "The WebView fixture did not expose its local test endpoint");
      await delay(150);
    }
    const browser = await chromium.connectOverCDP(cdp);
    const context = browser.contexts()[0];
    const page = context.pages()[0] ?? await context.waitForEvent("page", { timeout: 8_000 });
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.waitForURL((url) => url.origin === origin, { timeout: 8_000 });
    const response = await page.reload({ waitUntil: "domcontentloaded", timeout: 8_000 });
    const csp = response.headers()["content-security-policy"];
    assert(csp.includes("default-src 'none'"));
    const scripts = csp.split(";").map((directive) => directive.trim()).find((directive) => directive.startsWith("script-src "));
    assert.equal(scripts.includes("'unsafe-inline'"), dev);
    await page.getByRole("button", { name: "Add server", exact: true }).first().waitFor({ timeout: 8_000 });
    assert.equal(await page.evaluate(() => document.fonts.ready.then(() => document.fonts.check('14px "Inter Variable"'))), true);

    const permissions = await page.evaluate(async () => {
      const api = window.__TAURI_INTERNALS__;
      const invoke = (cmd, args) => api.invoke(cmd, args);
      const label = api.metadata.currentWindow.label;
      const servers = await invoke("list_servers");
      await invoke("plugin:window|set_theme", { label, value: "dark" });
      let statuses;
      const event = "server-statuses";
      const handler = api.transformCallback((message) => { statuses = message.payload; });
      const eventId = await invoke("plugin:event|listen", { event, target: { kind: "Any" }, handler });
      const server = await invoke("upsert_server", { input: {
        name: "WebView fixture", host: "fixture.invalid", port: 22, username: "fixture", authType: "key", labels: [],
      } });
      const infraRequest = {
        serverId: server.id, collectors: ["kubernetes", "docker_infra", "unknown"], summaryOnly: true,
      };
      const infra = await invoke("get_infra_snapshot", infraRequest);
      await invoke("refresh_infra", { serverId: server.id });
      const refreshedInfra = await invoke("get_infra_snapshot", infraRequest);
      const removal = await invoke("delete_server", { id: server.id });
      await invoke("plugin:event|unlisten", { event, eventId });
      const error = (command, args) => invoke(command, args).then(() => null, (reason) => String(reason));
      const dialog = await error("plugin:dialog|open", { options: 42 });
      const notification = await error("plugin:notification|is_permission_granted", {});
      const opener = await error("plugin:opener|open_url", {});
      const eventEmit = await error("plugin:event|emit", { event: "fixture", payload: [] });
      return { servers, statuses, infra, refreshedInfra, removal, dialog, notification, opener, eventEmit };
    });
    assert.deepEqual(permissions.servers, []);
    assert.deepEqual(permissions.statuses, []);
    for (const snapshots of [permissions.infra, permissions.refreshedInfra]) {
      assert.deepEqual(snapshots.map(({ collector, phase }) => [collector, phase]), [
        ["docker_infra", "loading"],
        ["kubernetes", kubernetesDisabled ? "disabled" : "loading"],
      ]);
      if (kubernetesDisabled) assert.deepEqual(snapshots[1].rows, []);
    }
    assert.equal(permissions.removal.cleanupPending, false);
    assert.match(permissions.dialog, /invalid args/i);
    assert.match(permissions.notification, /not allowed|denied/i);
    assert.match(permissions.opener, /not allowed|denied/i);
    assert.match(permissions.eventEmit, /not allowed|denied/i);
    const [selection] = await Promise.all([
      page.evaluate(({ title, fixture }) => window.__TAURI_INTERNALS__.invoke("plugin:dialog|open", {
        options: { title, defaultPath: fixture, multiple: false },
      }), { title: pickerTitle, fixture }),
      cancelFixturePicker(child.pid),
    ]);
    assert.equal(selection, null);

    const networkBlocked = await page.evaluate(async () => {
      const violation = new Promise((resolve) => document.addEventListener("securitypolicyviolation", (event) => {
        if (event.effectiveDirective === "connect-src") resolve(true);
      }, { once: true }));
      await fetch("https://example.invalid/policy-check").catch(() => null);
      return Promise.race([violation, new Promise((resolve) => setTimeout(() => resolve(false), 800))]);
    });
    assert.equal(networkBlocked, true);
    const beforePopup = new Set(context.pages());
    const popupReturned = await page.evaluate(() => {
      const popup = window.open("/settings", "_blank");
      return popup ? (popup.closed ? "closed" : "open") : "null";
    });
    await delay(250);
    const popupTargets = context.pages().filter((candidate) => !beforePopup.has(candidate)).map((candidate) => candidate.url());
    assert.deepEqual(popupTargets, [], `window.open returned ${popupReturned}; popup targets: ${popupTargets.join(", ")}`);
    await page.evaluate(() => { location.assign("https://example.invalid/"); });
    await delay(250);
    assert.equal(new URL(page.url()).origin, origin);
    const download = page.waitForEvent("download", { timeout: 8_000 });
    await page.evaluate(() => {
      const link = document.createElement("a");
      link.href = URL.createObjectURL(new Blob(["fixture"], { type: "text/plain" }));
      link.download = "fixture.txt";
      link.click();
      URL.revokeObjectURL(link.href);
    });
    assert.equal((await download).suggestedFilename(), "fixture.txt");
    assert.deepEqual(errors, []);
    console.log(`WebView2 ${dev ? "development" : "bundled"} CSP, IPC, theme, events, file picker, exports and navigation passed.`);
  } finally {
    await fs.writeFile(path.join(fixture, "stop"), "");
    const cleanExit = await Promise.race([exited.then(() => true), delay(4_000, false)]);
    if (!cleanExit) {
      child.kill();
      await exited;
    }
    const resolved = await fs.realpath(fixture);
    assert.equal(path.dirname(resolved), temp);
    assert(path.basename(resolved).startsWith("tracelyn-webview-"));
    await fs.rm(resolved, { recursive: true, force: true, maxRetries: 5, retryDelay: 150 });
  }
}

run().catch((error) => { console.error(error); process.exitCode = 1; });
