import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import test from "node:test";
import { hostKeyChallengeFromError } from "../src/lib/api.ts";
import { resolveTimeRange } from "../src/lib/time-range.ts";

function read(file) {
  return readFileSync(new URL(`../${file}`, import.meta.url), "utf8");
}

test("the frontend recognizes the SSH trust prompt and ordinary connection errors", () => {
  const first = {
    host: "fixture.invalid", port: 22, fingerprint: "SHA256:fixture", previousFingerprint: null,
  };
  const rotation = { ...first, previousFingerprint: "SHA256:previous" };
  assert.deepEqual(hostKeyChallengeFromError({ hostKey: first }), first);
  assert.deepEqual(hostKeyChallengeFromError({ hostKey: rotation }), rotation);
  assert.equal(hostKeyChallengeFromError("Connection timed out"), null);
  assert.equal(hostKeyChallengeFromError({ hostKey: { ...first, port: "22" } }), null);
  assert.equal(hostKeyChallengeFromError({ hostKey: { ...first, previousFingerprint: 0 } }), null);
});

test("time presets are based on a single clock value and preserve explicit ranges", () => {
  const now = Date.UTC(2026, 11, 1);
  assert.deepEqual(resolveTimeRange("live", now), {
    preset: "live", startMs: now - 15 * 60_000, endMs: now,
  });
  assert.deepEqual(resolveTimeRange("7d", now), {
    preset: "7d", startMs: now - 7 * 24 * 60 * 60_000, endMs: now,
  });
  assert.deepEqual(resolveTimeRange("custom", now, { startMs: 100, endMs: 200 }), {
    preset: "custom", startMs: 100, endMs: 200,
  });
});

test("production WebView policy excludes development scripts and remote plugin access", () => {
  const { app: { security } } = JSON.parse(read("src-tauri/tauri.conf.json"));
  const capability = JSON.parse(read("src-tauri/capabilities/default.json"));
  assert.equal(security.csp["default-src"], "'none'");
  assert.equal(security.csp["script-src"], "'self'");
  assert.equal(security.csp["connect-src"], "ipc: http://ipc.localhost");
  assert.deepEqual(security.capabilities, [capability.identifier]);
  assert.deepEqual(capability.webviews, ["main"]);
  assert.equal(capability.remote, undefined);
  assert.match(security.devCsp["connect-src"], /\bws:\/\/localhost:1420\b/);
});

test("the frontend, Tauri bundle and Rust package use the same release version", () => {
  const { version } = JSON.parse(read("package.json"));
  const lock = JSON.parse(read("package-lock.json"));
  assert.equal(lock.packages[""].version, version);
  assert.equal(JSON.parse(read("src-tauri/tauri.conf.json")).version, version);
  const rustPackage = read("src-tauri/Cargo.toml").match(/^\[package\]\s*\r?\n([^[]+)/m)?.[1];
  assert.equal(rustPackage?.match(/^version = "([^"]+)"$/m)?.[1], version);
  const rustLockVersion = read("src-tauri/Cargo.lock")
    .match(/^name = "tracelyn"\r?\nversion = "([^"]+)"$/m)?.[1];
  assert.equal(rustLockVersion, version);
});
