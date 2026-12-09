// Mac配布用の自己署名証明書を一度だけ作る（docs/06_execution/releases.md）。
// 秘密鍵とパスワードは出力しない。
import { X509Certificate, randomBytes } from "node:crypto";
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const dir =
  process.env.LOOPACT_SIGNING_DIR ??
  join(homedir(), ".config", "loopact", "macos-signing");
const pemOut =
  process.env.LOOPACT_SIGNING_PEM ??
  fileURLToPath(new URL("../src-tauri/macos-signing.pem", import.meta.url));
const p12 = join(dir, "certificate.p12");
const passwordFile = join(dir, "certificate.password");

if (process.platform !== "darwin") throw new Error("macOSで実行してください。");
if (existsSync(p12) || existsSync(passwordFile))
  throw new Error(
    `証明書は既にあります（${dir}）。作り直すと利用者の権限が外れるため、作り直しません。`,
  );

mkdirSync(dir, { recursive: true, mode: 0o700 });
chmodSync(dir, 0o700);
const work = join(dir, "work");
mkdirSync(work, { mode: 0o700 });
const password = randomBytes(24).toString("base64url");
const env = { ...process.env, LOOPACT_P12_PASSWORD: password };
const run = (args, message) => {
  const r = spawnSync("/usr/bin/openssl", args, { env, encoding: "utf8" });
  if (r.status !== 0) throw new Error(message);
};
try {
  const key = join(work, "key.pem");
  const cert = join(work, "cert.pem");
  run(
    [
      "req",
      "-x509",
      "-newkey",
      "rsa:3072",
      "-sha256",
      "-days",
      "7300",
      "-nodes",
      "-keyout",
      key,
      "-out",
      cert,
      "-subj",
      "/CN=LoopAct Code Signing",
      "-addext",
      "basicConstraints=critical,CA:false",
      "-addext",
      "keyUsage=critical,digitalSignature",
      "-addext",
      "extendedKeyUsage=critical,codeSigning",
    ],
    "証明書を作成できませんでした。",
  );
  run(
    [
      "pkcs12",
      "-export",
      "-inkey",
      key,
      "-in",
      cert,
      "-name",
      "LoopAct Code Signing",
      "-out",
      p12,
      "-passout",
      "env:LOOPACT_P12_PASSWORD",
    ],
    "PKCS#12を作成できませんでした。",
  );
  chmodSync(p12, 0o600);
  writeFileSync(passwordFile, password, { mode: 0o600 });
  copyFileSync(cert, pemOut);
  const fingerprint = new X509Certificate(readFileSync(cert)).fingerprint256;
  console.log(`証明書を作成しました（SHA-256 ${fingerprint}）。`);
  console.log(`秘密鍵入りPKCS#12とパスワード: ${dir}`);
  console.log(`公開証明書: ${pemOut}（コミットする）`);
} catch (e) {
  rmSync(p12, { force: true });
  rmSync(passwordFile, { force: true });
  throw e;
} finally {
  rmSync(work, { recursive: true, force: true });
}
