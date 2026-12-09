import { test } from "node:test";
import assert from "node:assert/strict";
import { fetchRust } from "../../scripts/fetch-rust.mjs";
test("Rust依存取得は失敗時だけ再試行し、成功時に止める", async () => {
  const waits = [];
  let calls = 0;
  const result = await fetchRust(
    () => (++calls < 3 ? 1 : 0),
    async (ms) => waits.push(ms),
  );
  assert.equal(result, 0);
  assert.equal(calls, 3);
  assert.deepEqual(waits, [5000, 10000]);
});
test("取得失敗が続いたら4回で失敗を返し、最初に成功したら待たない", async () => {
  let calls = 0;
  assert.equal(
    await fetchRust(
      () => {
        calls++;
        return 101;
      },
      async () => {},
    ),
    101,
  );
  assert.equal(calls, 4);
  assert.equal(
    await fetchRust(
      () => 0,
      async () => {
        assert.fail("成功時に待機しない");
      },
    ),
    0,
  );
});
