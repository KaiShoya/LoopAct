// manifestの全アートボードを原本からPNGへ出力する。
// 使い方: npm run design:export [-- 画面コード...]
import { mkdirSync } from "node:fs";
import path from "node:path";
import { openpencil, root } from "./cli.mjs";
import { previewTargets, readJson } from "./manifest.mjs";

const only = new Set(process.argv.slice(2));
const { targets } = previewTargets(readJson("design/manifest.json"));

try {
  for (const target of targets) {
    if (only.size > 0 && !only.has(target.label)) continue;
    mkdirSync(path.dirname(path.join(root, target.png)), { recursive: true });
    const args = [
      "export",
      target.file,
      "-o",
      target.png,
      "--font-policy",
      "strict",
    ];
    if (target.nodeId) args.push("--node", target.nodeId);
    openpencil(args, { capture: true });
    console.log(`${target.label} → ${target.png}`);
  }
} catch (error) {
  console.error(error.message);
  process.exit(1);
}
