// 配布用ビルド。更新署名を付け、Macは固定の証明書で署名して tmp/release/ へ集める。
import {
  copyFileSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  rmSync,
} from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyMacApp, withMacSigning } from "./macos-signing.mjs";
import { updateFiles } from "./release-config.mjs";

const pkg = JSON.parse(
  readFileSync(new URL("../package.json", import.meta.url), "utf8"),
);
const tauri = JSON.parse(
  readFileSync(
    new URL("../src-tauri/tauri.conf.json", import.meta.url),
    "utf8",
  ),
);
if (!process.env.TAURI_SIGNING_PRIVATE_KEY)
  throw new Error("更新署名の秘密鍵が必要です。");
const mac = process.platform === "darwin";
if (mac && process.arch !== "arm64")
  throw new Error("MacはApple Siliconで作ってください。");
if (!mac && !(process.platform === "win32" && process.arch === "x64"))
  throw new Error("Apple SiliconのmacOSかx64のWindowsで実行してください。");

const args = [
  fileURLToPath(new URL("./desktop.mjs", import.meta.url)),
  "build",
  "--features",
  "desktop",
  "--config",
  "src-tauri/tauri.release.conf.json",
  "--bundles",
  mac ? "app,dmg" : "nsis",
];
const build = (env) => {
  const r = spawnSync(process.execPath, args, { stdio: "inherit", env });
  if (r.status !== 0) throw new Error("配布用ビルドに失敗しました。");
};
const bundle = "src-tauri/target/release/bundle";
if (mac) {
  withMacSigning(process.env, (settings) => {
    build(settings.env);
    verifyMacApp(join(bundle, "macos", `${tauri.productName}.app`));
  });
} else {
  build(process.env);
}

const dest = "tmp/release";
rmSync(dest, { recursive: true, force: true });
mkdirSync(dest, { recursive: true });
const copy = (dir, match, to) => {
  const files = readdirSync(join(bundle, dir)).filter(match);
  if (files.length !== 1)
    throw new Error(`配布ファイルを特定できません: ${to}`);
  copyFileSync(join(bundle, dir, files[0]), join(dest, to));
};
const v = pkg.version;
const names = updateFiles(v);
if (mac) {
  const update = names["darwin-aarch64"];
  copy("macos", (n) => n === `${tauri.productName}.app.tar.gz`, update);
  copy(
    "macos",
    (n) => n === `${tauri.productName}.app.tar.gz.sig`,
    `${update}.sig`,
  );
  copy(
    "dmg",
    (n) => n.endsWith(".dmg") && n.includes(v),
    `LoopAct_${v}_darwin-aarch64.dmg`,
  );
} else {
  const update = names["windows-x86_64"];
  copy("nsis", (n) => n.endsWith("-setup.exe") && n.includes(v), update);
  copy(
    "nsis",
    (n) => n.endsWith("-setup.exe.sig") && n.includes(v),
    `${update}.sig`,
  );
}
console.log(`署名済みの配布ファイルを ${dest} へ用意しました。`);
