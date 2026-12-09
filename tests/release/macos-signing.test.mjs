import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { X509Certificate } from "node:crypto";
import {
  validateCertificate,
  validateRequirement,
  withMacSigning,
  verifyMacApp,
} from "../../scripts/macos-signing.mjs";

const pem = readFileSync(
  process.env.LOOPACT_SIGNING_PEM ??
    new URL("../../src-tauri/macos-signing.pem", import.meta.url),
);
const cert = new X509Certificate(pem);
const hash = cert.fingerprint.replaceAll(":", "");
const requirement = `identifier "com.bracelabs.loopact" and certificate root = H"${hash.toLowerCase()}"`;
const env = {
  LOOPACT_MACOS_CERTIFICATE: Buffer.from("synthetic p12").toString("base64"),
  LOOPACT_MACOS_CERTIFICATE_PASSWORD: "synthetic password",
};

test("固定した公開証明書だけを受け付け、不正・別証明書を拒否する", () => {
  assert.equal(validateCertificate(pem).identity, hash);
  assert.throws(() => validateCertificate("not a certificate"));
  const other = Buffer.from(cert.raw);
  other[other.length - 1] ^= 1;
  assert.throws(() => validateCertificate(other));
});

test("アプリ識別子と固定証明書に基づくDRを受け付け、cdhash・別証明書・別アプリを拒否する", () => {
  assert.doesNotThrow(() =>
    validateRequirement(`designated => ${requirement}`),
  );
  assert.doesNotThrow(() =>
    validateRequirement(
      `designated => ${requirement.replace("certificate root", "certificate leaf")}`,
    ),
  );
  for (const text of [
    'designated => cdhash H"1234"',
    requirement.replace(hash.toLowerCase(), "0".repeat(40)),
    requirement.replace("com.bracelabs.loopact", "com.example.other"),
    requirement + ' or cdhash H"1234"',
  ])
    assert.throws(() => validateRequirement(text));
});

function harness({ fail } = {}) {
  const calls = [];
  const run = (command, args, options) => {
    calls.push({ command, args, options });
    if (fail?.(command, args))
      throw new Error("synthetic secret must not escape");
    if (command === "/usr/bin/openssl") return pem.toString();
    if (args[0] === "list-keychains" && args.length === 3)
      return '    "/synthetic/login.keychain-db"\n    "/synthetic/path with space.keychain-db"\n';
    return "";
  };
  return { run, calls };
}

test("秘密値未設定・PKCS#12不正ではキーチェーン作成もビルドもしない", () => {
  for (const missing of [
    {},
    { ...env, LOOPACT_MACOS_CERTIFICATE_PASSWORD: "" },
    { ...env, LOOPACT_MACOS_CERTIFICATE: "bad!" },
  ]) {
    const { run, calls } = harness();
    assert.throws(() =>
      withMacSigning(missing, () => assert.fail("ビルドしてはいけない"), run),
    );
    assert.equal(calls.length, 0);
  }
  const { run, calls } = harness({ fail: (c) => c === "/usr/bin/openssl" });
  assert.throws(() => withMacSigning(env, () => assert.fail(), run), /証明書/);
  assert.equal(calls.filter((c) => c.command === "security").length, 0);
});

test("固定証明書を一時キーチェーンに取り込み、成功時も検索リストと一時ファイルを片付ける", () => {
  const { run, calls } = harness();
  let path;
  const result = withMacSigning(
    { ...env, APPLE_SIGNING_IDENTITY: "-", APPLE_CERTIFICATE: "unrelated" },
    (settings) => {
      path = settings.keychain;
      assert.ok(existsSync(settings.certificatePath));
      assert.equal(settings.env.APPLE_SIGNING_IDENTITY, hash);
      assert.equal(settings.env.APPLE_CERTIFICATE, undefined);
      assert.equal(settings.env.LOOPACT_MACOS_CERTIFICATE, undefined);
      return 42;
    },
    run,
  );
  assert.equal(result, 42);
  assert.equal(existsSync(path), false);
  const restore = calls.findLast((c) => c.args[0] === "list-keychains");
  assert.deepEqual(restore.args, [
    "list-keychains",
    "-d",
    "user",
    "-s",
    "/synthetic/login.keychain-db",
    "/synthetic/path with space.keychain-db",
  ]);
  assert.equal(calls.at(-1).args[0], "delete-keychain");
  assert.ok(
    !calls.some((c) =>
      ["default-keychain", "add-trusted-cert"].includes(c.args[0]),
    ),
  );
});

test("取込途中・ビルド失敗でも復元と削除を行い、コマンド由来の秘密値をエラーへ出さない", () => {
  for (const phase of ["import", "build"]) {
    const { run, calls } = harness({
      fail: (_c, args) => phase === "import" && args[0] === "import",
    });
    assert.throws(
      () =>
        withMacSigning(
          env,
          () => {
            throw new Error("人工のビルド失敗");
          },
          run,
        ),
      phase === "import" ? /取込/ : /人工のビルド失敗/,
    );
    assert.ok(
      calls.some((c) => c.args[0] === "list-keychains" && c.args[3] === "-s"),
    );
    assert.equal(calls.at(-1).args[0], "delete-keychain");
    const created = calls
      .find((c) => c.args[0] === "create-keychain")
      .args.at(-1);
    assert.equal(existsSync(created), false);
  }
});

test("配布前に署名の整合性・固定証明書・DRを検査し、不一致は拒否する", () => {
  const calls = [];
  const run = (command, args) => {
    calls.push({ command, args });
    return args[0] === "--display"
      ? `Executable=/synthetic/app\ndesignated => ${requirement}\n`
      : "";
  };
  verifyMacApp("/synthetic/app", run);
  assert.equal(calls.length, 3);
  assert.ok(calls[2].args.includes(`=${requirement}`));
  for (const failure of [0, 1, 2]) {
    let index = 0;
    assert.throws(() =>
      verifyMacApp("/synthetic/app", () => {
        if (index++ === failure) throw new Error("synthetic secret");
        return `designated => ${requirement}`;
      }),
    );
  }
  assert.throws(() =>
    verifyMacApp("/synthetic/app", () => 'designated => cdhash H"1234"'),
  );
});

test("証明書不一致では取込を開始せず、復元失敗でも削除を試みる", () => {
  const other = Buffer.from(cert.raw);
  other[other.length - 1] ^= 1;
  let changed = false;
  assert.throws(
    () =>
      withMacSigning(
        env,
        () => assert.fail(),
        (command) => {
          if (command === "/usr/bin/openssl") return other;
          changed = true;
          return "";
        },
      ),
    /固定証明書/,
  );
  assert.equal(changed, false);

  let additions = 0;
  const { run, calls } = harness({
    fail: (_c, args) =>
      args[0] === "list-keychains" && args[3] === "-s" && ++additions === 2,
  });
  assert.throws(() => withMacSigning(env, () => 42, run), /復元/);
  assert.equal(calls.at(-1).args[0], "delete-keychain");
});
