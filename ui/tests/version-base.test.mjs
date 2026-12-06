import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import vm from "node:vm";

test("baseOf finds the game version in loader and vanilla ids", () => {
  const source = readFileSync(new URL("../app.js", import.meta.url), "utf8");
  const fn = source.slice(source.indexOf("function baseOf"), source.indexOf("function loaderOf"));
  const context = {};
  vm.runInNewContext(`${fn}\nglobalThis.baseOf = baseOf;`, context);
  const { baseOf } = context;

  // Forge/NeoForge put the game version first; Fabric/Quilt put it last.
  assert.equal(baseOf("1.21.1-forge-52.0.1"), "1.21.1");
  assert.equal(baseOf("1.21.1-neoforge-21.1.80"), "1.21.1");
  assert.equal(baseOf("fabric-loader-0.16.9-1.21.1"), "1.21.1");
  assert.equal(baseOf("quilt-loader-0.27.1-1.21.1"), "1.21.1");
  assert.equal(baseOf("1.7.10-Forge10.13.4.1614"), "1.7.10");
  // Vanilla, snapshot and pre-release ids.
  assert.equal(baseOf("1.21.1"), "1.21.1");
  assert.equal(baseOf("24w14a"), "24w14a");
  assert.equal(baseOf("1.21.2-pre1"), "1.21.2-pre1");
  assert.equal(baseOf("a1.2.6"), "a1.2.6");
});
