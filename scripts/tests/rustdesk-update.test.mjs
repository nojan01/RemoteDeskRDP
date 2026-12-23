import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import ts from "typescript";
import vm from "node:vm";

const code = ts.transpileModule(readFileSync(new URL("../../src/updater.ts", import.meta.url), "utf8"), {
  compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 }
}).outputText;

function simulate({ first = false, accept = true, failed = false, current = false, upgrade = false } = {}) {
  const events = [];
  let marker = first ? null : "0.7.27";
  const api = {
    appVersion: async () => "0.7.27",
    revealMainWindow: async () => {},
    activeSessionCount: async () => 0,
    restartApplication: async () => events.push("restart"),
    check: async () => upgrade ? {
      currentVersion: "0.7.27", version: "0.7.28",
      downloadAndInstall: async () => events.push("manager")
    } : null,
    t: key => key,
    infoDialog: async text => events.push(text),
    confirmDialog: async text => { events.push(text); return text.includes("rdInstall") ? accept : true; },
    invoke: async command => {
      if (command === "rustdesk_status") return { installed: current ? "1.5.5" : null, available: "1.5.5", offer: !current, online: true };
      assert.equal(command, "open_rustdesk_installer");
      events.push("installer");
      if (failed) throw Error("offline");
    }
  };
  const ctx = { exports: {}, require: () => api, console, localStorage: {
    getItem: () => marker, setItem: (_, value) => marker = value
  }};
  vm.runInNewContext(code, ctx);
  return { events, check: ctx.exports.checkForUpdates };
}

test("first launch after legacy update offers missing RustDesk once and manual check retries", async () => {
  const app = simulate({first:true, accept:false});
  await app.check(); await app.check();
  assert.equal(app.events.length, 1);
  assert.match(app.events[0], /rdInstall/);
  await app.check(true);
  assert.equal(app.events.length, 2);
});
test("RustDesk choice is independent of the manager update", async () => {
  for (const accept of [true,false]) {
    const app = simulate({upgrade:true, accept});
    await app.check();
    assert.equal(app.events.includes("installer"), accept);
    assert.ok(app.events.some(s=>s.includes("rdInstall")));
    assert.ok(app.events.includes("manager"));
    assert.equal(app.events.at(-1), "restart");
  }
});
test("optional installer failure does not interrupt manager update", async () => {
  const app = simulate({upgrade:true, failed:true});
  await app.check();
  assert.ok(app.events.includes("update.rdFailed"));
  assert.equal(app.events.at(-1), "restart");
});
test("current installation is not offered again", async () => {
  const app = simulate({first:true, current:true});
  await app.check();
  assert.deepEqual(app.events, []);
});
