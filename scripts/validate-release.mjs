// タグ・npm・Tauri・Cargoのバージョンと、更新の設定がそろっているかを確かめる。
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { endpoint } from "./release-config.mjs";

export function validateRelease({ tag, pkg, tauri, cargo }) {
  const cargoVersion = cargo.match(/^version = "([^"]+)"/m)?.[1];
  if (
    !/^v\d+\.\d+\.\d+$/.test(tag ?? "") ||
    tag !== `v${pkg.version}` ||
    pkg.version !== tauri.version ||
    pkg.version !== cargoVersion
  )
    throw new Error("タグ・npm・Tauri・Cargoのバージョンが一致していません。");
  const updater = tauri.plugins?.updater;
  if (
    !updater?.pubkey ||
    updater.endpoints?.length !== 1 ||
    updater.endpoints[0] !== endpoint
  )
    throw new Error("更新の公開鍵と確認先を確認してください。");
}

if (
  process.argv[1] &&
  fileURLToPath(import.meta.url) === resolve(process.argv[1])
) {
  validateRelease({
    tag: process.env.RELEASE_TAG,
    pkg: JSON.parse(readFileSync("package.json", "utf8")),
    tauri: JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8")),
    cargo: readFileSync("src-tauri/Cargo.toml", "utf8"),
  });
  console.log("バージョンと更新の設定を確認しました。");
}
