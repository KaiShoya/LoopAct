import { X509Certificate, randomBytes } from "node:crypto";
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

// 配布用に固定した公開証明書。テストでは差し替える。
const pemPath =
  process.env.LOOPACT_SIGNING_PEM ??
  fileURLToPath(new URL("../src-tauri/macos-signing.pem", import.meta.url));
let cached;
const pinnedCert = () =>
  (cached ??= new X509Certificate(readFileSync(pemPath)));
const compact = (hash) => hash.replaceAll(":", "").toUpperCase();
export const identifier = JSON.parse(
  readFileSync(
    new URL("../src-tauri/tauri.conf.json", import.meta.url),
    "utf8",
  ),
).identifier;

export function validateCertificate(pem) {
  let cert;
  try {
    cert = new X509Certificate(pem);
  } catch {
    throw new Error("署名用証明書を読み取れません。");
  }
  if (compact(cert.fingerprint256) !== compact(pinnedCert().fingerprint256))
    throw new Error(
      "配布用の固定証明書と一致しません。証明書を作り直さず、既存の秘密鍵を確認してください。",
    );
  return { identity: compact(cert.fingerprint) };
}

export function validateRequirement(output) {
  const actual = output
    .split("\n")
    .find((line) => line.startsWith("designated => "))
    ?.slice("designated => ".length)
    .trim();
  // 自己署名証明書では leaf と root が同じ証明書を指す。codesignはどちらかで記録する。
  const hash = compact(pinnedCert().fingerprint).toLowerCase();
  const expected = ["leaf", "root"].map(
    (at) => `identifier "${identifier}" and certificate ${at} = H"${hash}"`,
  );
  if (!expected.includes(actual))
    throw new Error(
      "アプリの継続署名要件が一致しません。ad-hoc署名では配布できません。",
    );
  return actual;
}

// コマンド出力・引数には秘密値があり得るため、失敗時は固定メッセージだけを返す。
function execute(command, args, options = {}) {
  const result = spawnSync(command, args, { encoding: "utf8", ...options });
  if (result.status !== 0) throw new Error("署名コマンドに失敗しました。");
  return (result.stdout ?? "") + (result.stderr ?? "");
}
function checked(run, message, command, args, options) {
  try {
    return run(command, args, options);
  } catch {
    throw new Error(message);
  }
}

export function withMacSigning(env, action, run = execute) {
  const encoded = env.LOOPACT_MACOS_CERTIFICATE;
  const password = env.LOOPACT_MACOS_CERTIFICATE_PASSWORD;
  if (
    !encoded ||
    !password ||
    !/^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/.test(
      encoded,
    )
  )
    throw new Error("Mac配布用の証明書とパスワードが必要です。");
  const bytes = Buffer.from(encoded, "base64");
  const pem = checked(
    run,
    "署名用証明書を検証できません。",
    "/usr/bin/openssl",
    [
      "pkcs12",
      "-clcerts",
      "-nokeys",
      "-passin",
      "env:LOOPACT_MACOS_CERTIFICATE_PASSWORD",
    ],
    { input: bytes, env },
  );
  const { identity } = validateCertificate(pem);
  const previousOutput = checked(
    run,
    "キーチェーンの検索リストを取得できません。",
    "security",
    ["list-keychains", "-d", "user"],
  );
  const previous = previousOutput
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => JSON.parse(line));
  if (!previous.length || !previous.every((path) => typeof path === "string"))
    throw new Error("キーチェーンの検索リストを復元できません。");
  const directory = mkdtempSync(join(tmpdir(), "loopact-macos-signing-"));
  const keychain = join(directory, "build.keychain-db");
  const certificatePath = join(directory, "certificate.p12");
  const keychainPassword = randomBytes(32).toString("hex");
  let created = false;
  const security = (message, args) => checked(run, message, "security", args);
  try {
    writeFileSync(certificatePath, bytes, { mode: 0o600 });
    security("署名用キーチェーンを作成できません。", [
      "create-keychain",
      "-p",
      keychainPassword,
      keychain,
    ]);
    created = true;
    security("署名用キーチェーンを開けません。", [
      "unlock-keychain",
      "-p",
      keychainPassword,
      keychain,
    ]);
    security("署名用キーチェーンを設定できません。", [
      "set-keychain-settings",
      "-t",
      "3600",
      "-u",
      keychain,
    ]);
    security("署名用証明書の取込に失敗しました。", [
      "import",
      certificatePath,
      "-k",
      keychain,
      "-P",
      password,
      "-T",
      "/usr/bin/codesign",
    ]);
    security("署名用秘密鍵の利用を設定できません。", [
      "set-key-partition-list",
      "-S",
      "apple-tool:,apple:,codesign:",
      "-s",
      "-k",
      keychainPassword,
      keychain,
    ]);
    security("署名用キーチェーンを検索対象にできません。", [
      "list-keychains",
      "-d",
      "user",
      "-s",
      ...previous,
      keychain,
    ]);
    const childEnv = { ...env, APPLE_SIGNING_IDENTITY: identity };
    // Tauri側で再取込・別証明書への差替えをさせない。
    for (const key of [
      "APPLE_CERTIFICATE",
      "APPLE_CERTIFICATE_PASSWORD",
      "LOOPACT_MACOS_CERTIFICATE",
      "LOOPACT_MACOS_CERTIFICATE_PASSWORD",
    ])
      delete childEnv[key];
    return action({ env: childEnv, keychain, certificatePath });
  } finally {
    bytes.fill(0);
    try {
      if (created) {
        try {
          security("キーチェーンの検索リストを復元できません。", [
            "list-keychains",
            "-d",
            "user",
            "-s",
            ...previous,
          ]);
        } finally {
          security("署名用キーチェーンを削除できません。", [
            "delete-keychain",
            keychain,
          ]);
        }
      }
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  }
}

export function verifyMacApp(path, run = execute) {
  checked(run, "配布アプリのコード署名が不正です。", "codesign", [
    "--verify",
    "--strict",
    "--deep",
    path,
  ]);
  const requirement = validateRequirement(
    checked(run, "配布アプリの署名要件を取得できません。", "codesign", [
      "--display",
      "-r-",
      path,
    ]),
  );
  checked(run, "配布アプリの証明書が一致しません。", "codesign", [
    "--verify",
    "--strict",
    "-R",
    `=${requirement}`,
    path,
  ]);
}
