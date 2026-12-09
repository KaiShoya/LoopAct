// Draft Releaseの配布ファイルと署名から latest.json を作って登録する。
import { writeFileSync, mkdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { owner, repo, updateFiles, downloadUrl } from "./release-config.mjs";

const fullName = `${owner}/${repo}`;

export async function manifestForRelease(release, readSignature) {
  const tag = release.tag_name ?? "";
  if (!/^v\d+\.\d+\.\d+$/.test(tag))
    throw new Error("安定版のバージョンタグを指定してください。");
  const version = tag.slice(1);
  const pick = (name) => {
    const found = (release.assets ?? []).filter((a) => a.name === name);
    if (
      found.length !== 1 ||
      !Number.isSafeInteger(found[0].id) ||
      found[0].id <= 0
    )
      throw new Error(`配布ファイルが不足または重複しています: ${name}`);
    return found[0];
  };
  const platforms = {};
  for (const [target, name] of Object.entries(updateFiles(version))) {
    pick(name);
    const signature = String(
      await readSignature(pick(`${name}.sig`).id),
    ).trim();
    if (!signature) throw new Error(`署名が空です: ${name}`);
    platforms[target] = { url: downloadUrl(tag, name), signature };
  }
  return {
    version,
    notes: release.body ?? "",
    pub_date: new Date().toISOString(),
    platforms,
  };
}

function gh(args) {
  const r = spawnSync("gh", args, {
    encoding: "utf8",
    maxBuffer: 4 * 1024 * 1024,
  });
  if (r.status !== 0)
    throw new Error("GitHub Releaseの情報を取得できませんでした。");
  return r.stdout;
}

/** DraftはタグのAPIで取れないため、IDを調べてから取得する。 */
export function draftForTag(tag, request = gh) {
  const { databaseId } = JSON.parse(
    request([
      "release",
      "view",
      tag,
      "--repo",
      fullName,
      "--json",
      "databaseId",
    ]),
  );
  if (!Number.isSafeInteger(databaseId) || databaseId <= 0)
    throw new Error("Release IDが不正です。");
  const release = JSON.parse(
    request(["api", `repos/${fullName}/releases/${databaseId}`]),
  );
  if (!release.draft || release.tag_name !== tag)
    throw new Error(
      "指定したタグのDraft Releaseに対してだけ更新情報を作れます。",
    );
  return release;
}

if (
  process.argv[1] &&
  fileURLToPath(import.meta.url) === resolve(process.argv[1])
) {
  const tag = process.argv[2];
  if (!/^v\d+\.\d+\.\d+$/.test(tag ?? ""))
    throw new Error("バージョンタグが必要です。");
  const release = draftForTag(tag);
  const manifest = await manifestForRelease(release, async (id) =>
    gh([
      "api",
      `repos/${fullName}/releases/assets/${id}`,
      "-H",
      "Accept: application/octet-stream",
    ]),
  );
  mkdirSync("tmp", { recursive: true });
  writeFileSync("tmp/latest.json", JSON.stringify(manifest, null, 2) + "\n");
  gh([
    "release",
    "upload",
    tag,
    "tmp/latest.json",
    "--repo",
    fullName,
    "--clobber",
  ]);
  console.log("更新情報（latest.json）をDraft Releaseへ登録しました。");
}
