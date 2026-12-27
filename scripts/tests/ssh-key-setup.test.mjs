import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const script = readFileSync("src-tauri/src/setup-key.sh", "utf8");
test("Unix key setup preserves existing keys and is idempotent", () => {
  const home = mkdtempSync(join(tmpdir(), "ssh-test-"));
  try {
    const remote = script.split("remote='")[1].split("'\nelse")[0];
    const file = join(home, ".ssh", "authorized_keys");
    for (const input of ["existing", "new", "new"]) {
      execFileSync("/bin/sh", ["-c", remote], { env: { ...process.env, HOME: home }, input: input + "\n" });
    }
    assert.deepEqual(readFileSync(file, "utf8").trim().split(/\s+/), ["existing", "new"]);
  } finally { rmSync(home, { recursive: true, force: true }); }
});
