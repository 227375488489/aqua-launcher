import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import vm from "node:vm";

test("appendLog caps state and rendered console at 300 lines", () => {
  const source = readFileSync(new URL("../app.js", import.meta.url), "utf8");
  const fn = source.slice(source.indexOf("function appendLog"), source.indexOf("async function bindBackend"));
  const children = [];
  const body = {
    children,
    scrollTop: 0,
    scrollHeight: 0,
    append(node) { children.push(node); },
    get firstElementChild() { return children[0] || null; },
  };
  const context = {
    S: { log: [] },
    $: () => body,
    document: {
      createElement: () => ({
        remove() { children.splice(children.indexOf(this), 1); },
      }),
    },
  };
  vm.runInNewContext(`${fn}\nglobalThis.appendLog = appendLog;`, context);
  for (let i = 0; i < 350; i += 1) context.appendLog(`line ${i}`);
  assert.equal(context.S.log.length, 300);
  assert.equal(children.length, 300);
  assert.equal(children[0].textContent, "line 50");
});
