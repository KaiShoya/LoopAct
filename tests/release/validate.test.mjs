import { test } from "node:test";
import assert from "node:assert/strict";
import { validateRelease } from "../../scripts/validate-release.mjs";

const tauri = {
  version: "0.2.0",
  identifier: "com.bracelabs.loopact",
  plugins: {
    updater: {
      pubkey: "public-key",
      endpoints: [
        "https://github.com/KaiShoya/LoopAct/releases/latest/download/latest.json",
      ],
    },
  },
};
const ok = {
  tag: "v0.2.0",
  pkg: { version: "0.2.0" },
  tauri,
  cargo: '[package]\nname = "loopact"\nversion = "0.2.0"\n',
};

test("タグと3つのバージョン・更新設定が合っていれば通す", () => {
  assert.doesNotThrow(() => validateRelease(ok));
});

test("バージョンの不一致を拒否する", () => {
  assert.throws(() => validateRelease({ ...ok, tag: "v0.2.1" }), /バージョン/);
  assert.throws(() => validateRelease({ ...ok, tag: "0.2.0" }), /バージョン/);
  assert.throws(
    () => validateRelease({ ...ok, pkg: { version: "0.1.0" } }),
    /バージョン/,
  );
  assert.throws(
    () => validateRelease({ ...ok, tauri: { ...tauri, version: "0.1.0" } }),
    /バージョン/,
  );
  assert.throws(
    () => validateRelease({ ...ok, cargo: 'version = "0.1.0"\n' }),
    /バージョン/,
  );
});

test("公開鍵がないか確認先が違えば拒否する", () => {
  const updater = tauri.plugins.updater;
  for (const bad of [
    { ...updater, pubkey: "" },
    { ...updater, endpoints: [] },
    { ...updater, endpoints: ["https://example.com/latest.json"] },
  ])
    assert.throws(
      () =>
        validateRelease({
          ...ok,
          tauri: { ...tauri, plugins: { updater: bad } },
        }),
      /更新/,
    );
});
