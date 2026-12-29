import assert from "node:assert/strict";
import { copyFileSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { createContext, SourceTextModule } from "node:vm";

import {
  example,
  valueAt,
} from "pleand/crates/pleand-javascript/tests/projects";
import {
  bytesOfTheModule,
  folderOfTheModule,
  loadedModule,
  moduleWithoutItsBytes,
} from "pleand/crates/pleand-javascript/tests/the-module";

const PROGRAM = `
import { generate, initSync, planAfter, things } from "./pleand.js";

export function kindsOfTheAnswers(bytes, json) {
  initSync({ module: bytes });
  const files = JSON.parse(json);
  const answers = [
    things(files),
    generate(files, {}),
    planAfter(files, "0001_first"),
  ];
  return JSON.stringify(answers.map((answer) => answer.kind));
}
`;

async function programInAContextWithoutNode(folder: string) {
  const context = createContext({ TextDecoder, TextEncoder });
  const file = join(folder, "pleand.js");
  const module = new SourceTextModule(readFileSync(file, "utf8"), { context });
  const program = new SourceTextModule(PROGRAM, { context });
  await program.link((specifier) => {
    assert.equal(specifier, "./pleand.js");
    return module;
  });
  await program.evaluate();
  return program.namespace;
}

test("a program that runs in Node", async () => {
  const { things, generate, planAfter } = await loadedModule("a-program");
  const answers = [
    things(example),
    generate(example, {}),
    planAfter(example, "0001_first"),
  ];
  assert.deepEqual(
    answers.map((answer) => valueAt(answer, "kind")),
    ["things", "nothing", "plan"],
  );
  assert.deepEqual(answers, JSON.parse(JSON.stringify(answers)));
});

test("a call before the bytes were given", async () => {
  const { things } = await moduleWithoutItsBytes("without-its-bytes");
  assert.throws(() => things(example));
});

test("a context without what Node gives", async (context) => {
  const folder = mkdtempSync(join(tmpdir(), "pleand-javascript-"));
  context.after(() => {
    rmSync(folder, { recursive: true });
  });
  copyFileSync(join(folderOfTheModule, "pleand.js"), join(folder, "pleand.js"));
  const kinds = valueAt(
    await programInAContextWithoutNode(folder),
    "kindsOfTheAnswers",
  );
  assert.ok(typeof kinds === "function");
  assert.equal(
    Reflect.apply(kinds, undefined, [
      bytesOfTheModule(),
      JSON.stringify(example),
    ]),
    '["things","nothing","plan"]',
  );
});
