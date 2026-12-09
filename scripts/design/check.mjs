// 原本・manifest・部品一覧・画像の対応を確認する。
// 原本を開き直してノードの実在と名前、フォントの置換、PNGの実在を確かめる。
import { existsSync } from "node:fs";
import path from "node:path";
import { openpencil, root } from "./cli.mjs";
import { readJson } from "./manifest.mjs";

const errors = [];
const manifest = readJson("design/manifest.json");
const catalog = readJson(manifest.foundations.catalog);
const exists = (relative) => existsSync(path.join(root, relative));

function nodesOf(file) {
  const out = openpencil(["tree", file, "--depth", "1"], { capture: true });
  const nodes = new Map();
  for (const line of out.split("\n")) {
    const match = line.match(/"([^"]+)" \(([^)]+)\)/);
    if (match) nodes.set(match[2], match[1]);
  }
  return nodes;
}

function evalJson(file, code) {
  return JSON.parse(
    openpencil(["eval", file, "--json", "-c", code], { capture: true }),
  );
}

function checkFonts(file) {
  const out = openpencil(["fonts", file], { capture: true });
  const families = [...out.matchAll(/\[([^\]]+)\] "/g)]
    .map((m) => m[1])
    .filter((f) => !/^\d+$/.test(f));
  const others = families.filter((family) => family !== "Hiragino Sans");
  if (others.length > 0)
    errors.push(
      `${file}: ヒラギノ角ゴ以外のフォントがあります（${[...new Set(others)].join(", ")}）`,
    );
  if (/substituted|missing/.test(out))
    errors.push(`${file}: 置き換えられたフォントがあります`);
}

const allSets = `return figma.root.findAll(n=>n.type==="COMPONENT_SET").map(s=>({id:s.id,name:s.name,variants:s.children.map(c=>c.id)}))`;

// 部品一覧
if (!exists(catalog.file)) errors.push(`${catalog.file} がありません`);
else {
  const sets = new Map(evalJson(catalog.file, allSets).map((s) => [s.id, s]));
  for (const component of catalog.components) {
    const set = sets.get(component.nodeId);
    if (!set || set.name !== component.name)
      errors.push(
        `${component.key} ${component.name}: 原本にノード ${component.nodeId} がありません`,
      );
    for (const variant of component.variants) {
      if (set && !set.variants.includes(variant.nodeId))
        errors.push(
          `${component.key} ${variant.name}: バリアントのノードがありません`,
        );
    }
  }
  checkFonts(catalog.file);
}

// 機能別の原本
const codes = new Set();
for (const feature of manifest.features) {
  if (!exists(feature.file)) {
    errors.push(`${feature.file} がありません`);
    continue;
  }
  if (!exists(feature.doc)) errors.push(`${feature.doc} がありません`);
  const nodes = nodesOf(feature.file);
  for (const screen of feature.screens) {
    if (codes.has(screen.code))
      errors.push(`${screen.code}: 画面コードが重複しています`);
    codes.add(screen.code);
    if (nodes.get(screen.nodeId) !== screen.code)
      errors.push(
        `${screen.code}: ${feature.file} にノード ${screen.nodeId} がありません`,
      );
    if (!exists(screen.preview))
      errors.push(`${screen.code}: ${screen.preview} がありません`);
    if (
      screen.parent &&
      !manifest.features.some((f) =>
        f.screens.some((s) => s.code === screen.parent),
      )
    ) {
      errors.push(
        `${screen.code}: 親画面 ${screen.parent} が manifest にありません`,
      );
    }
  }
  const boards = [...nodes.values()].filter((name) =>
    /^[A-Z]+-\d+$/.test(name),
  );
  for (const name of boards) {
    if (!feature.screens.some((s) => s.code === name))
      errors.push(`${feature.file}: ${name} が manifest にありません`);
  }
  if (feature.components) {
    const map = readJson(feature.components);
    const sets = new Map(evalJson(feature.file, allSets).map((s) => [s.id, s]));
    for (const component of map.components) {
      if (!sets.has(component.nodeId))
        errors.push(
          `${feature.file}: ${component.key} の複製 ${component.nodeId} がありません`,
        );
      const source = catalog.components.find((c) => c.key === component.key);
      if (!source || source.nodeId !== component.source.nodeId)
        errors.push(
          `${feature.components}: ${component.key} の参照元が部品一覧と一致しません`,
        );
    }
    if (map.catalogVersion !== catalog.version)
      errors.push(
        `${feature.components}: 部品一覧の版 ${catalog.version} と一致しません`,
      );
  }
  checkFonts(feature.file);
}
if (!exists(manifest.foundations.preview))
  errors.push(`${manifest.foundations.preview} がありません`);

if (errors.length > 0) {
  for (const error of errors) console.error(`✗ ${error}`);
  process.exit(1);
}
console.log(
  `✓ 部品 ${catalog.components.length} 件・画面 ${codes.size} 件の対応を確認しました`,
);
