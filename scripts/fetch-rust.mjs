import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";
// 依存取得だけを再試行する。テスト失敗を再試行で隠さない。
export async function fetchRust(run, wait) {
  let status = 1;
  for (let attempt = 0; attempt < 4; attempt++) {
    if (attempt) await wait(5000 * 2 ** (attempt - 1));
    status = run() ?? 1;
    if (status === 0) return 0;
  }
  return status;
}
if (
  process.argv[1] &&
  import.meta.url === pathToFileURL(process.argv[1]).href
) {
  const result = await fetchRust(
    () =>
      spawnSync(
        "cargo",
        ["fetch", "--locked", "--manifest-path", "src-tauri/Cargo.toml"],
        {
          stdio: "inherit",
          env: { ...process.env, CARGO_NET_OFFLINE: "false" },
        },
      ).status,
    (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
  );
  process.exitCode = result;
}
