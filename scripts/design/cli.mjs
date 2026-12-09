// design/tooling に固定したOpenPencil CLIを呼び出す。
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import path from "node:path";

export const root = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "../..",
);
const bin = path.join(root, "design/tooling/node_modules/.bin/openpencil");

export function openpencil(args, { capture = false } = {}) {
  if (!existsSync(bin)) {
    throw new Error(
      "OpenPencil CLIがありません。`npm --prefix design/tooling ci` を実行してください。",
    );
  }
  const result = spawnSync(bin, args, {
    cwd: root,
    encoding: "utf8",
    stdio: capture ? ["ignore", "pipe", "pipe"] : "inherit",
  });
  if (result.status !== 0) {
    const detail = capture ? `\n${result.stderr || result.stdout}` : "";
    throw new Error(
      `openpencil ${args[0]} が失敗しました（終了コード ${result.status}）${detail}`,
    );
  }
  return result.stdout ?? "";
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    openpencil(process.argv.slice(2));
  } catch (error) {
    console.error(error.message);
    process.exit(1);
  }
}
