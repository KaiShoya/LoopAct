import { readFileSync } from "node:fs";
import path from "node:path";
import { root } from "./cli.mjs";

export function readJson(relative) {
  return JSON.parse(readFileSync(path.join(root, relative), "utf8"));
}

/** manifestに載っているPNGと、その出力元（原本ファイル・ノードID）の一覧。 */
export function previewTargets(manifest) {
  const targets = [];
  const catalog = readJson(manifest.foundations.catalog);
  targets.push({
    file: manifest.foundations.file,
    nodeId: null,
    png: manifest.foundations.preview,
    label: "foundations",
  });
  for (const feature of manifest.features) {
    for (const screen of feature.screens) {
      targets.push({
        file: feature.file,
        nodeId: screen.nodeId,
        png: screen.preview,
        label: screen.code,
      });
    }
  }
  return { targets, catalog };
}
