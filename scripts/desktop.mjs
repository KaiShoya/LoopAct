import { spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";
const cli = fileURLToPath(
  new URL("../node_modules/@tauri-apps/cli/tauri.js", import.meta.url),
);
const result = spawnSync(process.execPath, [cli, ...process.argv.slice(2)], {
  stdio: "inherit",
  env: {
    ...process.env,
    PATH:
      join(homedir(), ".cargo", "bin") + delimiter + (process.env.PATH ?? ""),
  },
});
if (result.error) {
  console.error(
    "Tauri CLIを起動できませんでした。依存関係を確認してください。",
  );
  process.exit(1);
}
process.exit(result.status ?? 1);
