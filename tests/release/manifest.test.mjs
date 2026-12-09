import { test } from "node:test";
import assert from "node:assert/strict";
import {
  draftForTag,
  manifestForRelease,
} from "../../scripts/release-manifest.mjs";

const assets = [
  { id: 1, name: "LoopAct_0.2.0_darwin-aarch64.app.tar.gz" },
  { id: 2, name: "LoopAct_0.2.0_darwin-aarch64.app.tar.gz.sig" },
  { id: 3, name: "LoopAct_0.2.0_darwin-aarch64.dmg" },
  { id: 4, name: "LoopAct_0.2.0_windows-x86_64-setup.exe" },
  { id: 5, name: "LoopAct_0.2.0_windows-x86_64-setup.exe.sig" },
];
const sign = async (id) => `signature-${id}\n`;

test("MacとWindowsの公開URLと署名でmanifestを作る", async () => {
  const m = await manifestForRelease(
    { tag_name: "v0.2.0", body: "変更点", assets },
    sign,
  );
  assert.equal(m.version, "0.2.0");
  assert.equal(m.notes, "変更点");
  assert.deepEqual(m.platforms, {
    "darwin-aarch64": {
      url: "https://github.com/KaiShoya/LoopAct/releases/download/v0.2.0/LoopAct_0.2.0_darwin-aarch64.app.tar.gz",
      signature: "signature-2",
    },
    "windows-x86_64": {
      url: "https://github.com/KaiShoya/LoopAct/releases/download/v0.2.0/LoopAct_0.2.0_windows-x86_64-setup.exe",
      signature: "signature-5",
    },
  });
});

test("どちらかのOSの配布ファイルか署名が欠けていたら作らない", async () => {
  for (const missing of [0, 1, 3, 4]) {
    const partial = assets.filter((_, i) => i !== missing);
    await assert.rejects(() =>
      manifestForRelease({ tag_name: "v0.2.0", assets: partial }, sign),
    );
  }
  await assert.rejects(() =>
    manifestForRelease({ tag_name: "v0.2.0", assets }, async () => " \n"),
  );
});

test("重複したファイルと安定版でないタグを拒否する", async () => {
  await assert.rejects(() =>
    manifestForRelease(
      { tag_name: "v0.2.0", assets: [...assets, assets[0]] },
      sign,
    ),
  );
  for (const tag of ["0.2.0", "v0.2", "v0.2.0-beta.1", "latest"])
    await assert.rejects(() =>
      manifestForRelease({ tag_name: tag, assets }, sign),
    );
});

test("DraftをIDで取得し、公開済み・別タグを拒否する", () => {
  const request = (release) => (args) => {
    if (args[0] === "release" && args[1] === "view")
      return JSON.stringify({ databaseId: 123 });
    if (args.join(" ") === "api repos/KaiShoya/LoopAct/releases/123")
      return JSON.stringify(release);
    throw new Error("想定外の呼び出し");
  };
  const draft = { id: 123, draft: true, tag_name: "v0.2.0", assets };
  assert.deepEqual(draftForTag("v0.2.0", request(draft)), draft);
  assert.throws(() =>
    draftForTag("v0.2.0", request({ ...draft, draft: false })),
  );
  assert.throws(() =>
    draftForTag("v0.2.0", request({ ...draft, tag_name: "v0.3.0" })),
  );
});
