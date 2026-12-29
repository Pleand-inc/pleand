import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";

import { example, state } from "pleand/crates/pleand-javascript/tests/projects";
import type { Texts } from "pleand/crates/pleand-javascript/tests/projects";
import {
  generate,
  planAfter,
  things,
} from "pleand/crates/pleand-javascript/tests/the-module";

const repository = join(import.meta.dirname, "../../../..");

const LINE_OF_A_FAULT = /^error: (.*)$/gm;

function messagesOfTheCommand(files: Texts) {
  const folder = mkdtempSync(join(tmpdir(), "pleand-javascript-"));
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(folder, path)), { recursive: true });
    writeFileSync(join(folder, path), text);
  }
  const words = ["run", "--quiet", "--locked", "--package", "pleand"];
  const { stderr, status } = spawnSync(
    "cargo",
    [...words, "--", "generate", folder],
    { cwd: repository, encoding: "utf8" },
  );
  rmSync(folder, { recursive: true });
  assert.equal(status, 1, stderr);
  return Array.from(stderr.matchAll(LINE_OF_A_FAULT), ([, message]) => message);
}

test("a fault with a place and one without", () => {
  const missing = { ...example, "main.pleand": "let a = missing\n" };
  const { "migrations/sum": sum, ...withoutSum } = example;
  assert.notEqual(sum, undefined);
  assert.deepEqual(things(missing), {
    kind: "faults",
    faults: messagesOfTheCommand(missing).map((message) => ({
      file: "main.pleand",
      place: { line: 1, column: 9 },
      message,
    })),
  });
  assert.deepEqual(things(withoutSum), {
    kind: "faults",
    faults: messagesOfTheCommand(withoutSum).map((message) => ({
      file: "migrations/sum",
      place: null,
      message,
    })),
  });
});

test("a character that is two units of JavaScript before the fault", () => {
  assert.partialDeepStrictEqual(things(state('let a = ("👕", missing)\n')), {
    kind: "faults",
    faults: [{ file: "main.pleand", place: { line: 1, column: 15 } }],
  });
});

test("the same fault from each function", () => {
  const files = state('let a = ("👕", missing)\n');
  const faults = things(files);
  assert.partialDeepStrictEqual(faults, { kind: "faults" });
  assert.deepEqual(generate(files, {}), faults);
  assert.deepEqual(planAfter(files, null), faults);
});
