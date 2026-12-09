// 配布先と配布ファイル名（docs/03_spec/updater.md）。
export const owner = "KaiShoya";
export const repo = "LoopAct";
export const endpoint = `https://github.com/${owner}/${repo}/releases/latest/download/latest.json`;

/** 更新対象ごとの、Releaseに登録する更新用ファイル名。 */
export const updateFiles = (version) => ({
  "darwin-aarch64": `LoopAct_${version}_darwin-aarch64.app.tar.gz`,
  "windows-x86_64": `LoopAct_${version}_windows-x86_64-setup.exe`,
});

export const downloadUrl = (tag, name) =>
  `https://github.com/${owner}/${repo}/releases/download/${tag}/${name}`;
