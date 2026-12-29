import assert from "node:assert/strict";
import { test } from "node:test";

import { example, state } from "pleand/crates/pleand-javascript/tests/projects";
import {
  generate,
  planAfter,
  things,
} from "pleand/crates/pleand-javascript/tests/the-module";

class Project {
  paths() {
    return Object.keys(this);
  }
}

const HALF_OF_A_CHARACTER = "\ud83d";

function assertThrows(call: () => unknown, message: RegExp) {
  assert.throws(call, { name: "Error", message });
}

test("files of another form", () => {
  const noPlainObject = /^`files` is no plain object$/;
  const missing = new Array<unknown>();
  assertThrows(() => things(...missing), noPlainObject);
  for (const files of [
    undefined,
    null,
    Object.entries(example),
    example["main.pleand"],
    new Map(Object.entries(example)),
    Object.assign(new Project(), example),
  ]) {
    assertThrows(() => things(files), noPlainObject);
  }
  for (const text of [1, undefined]) {
    assertThrows(
      () => things({ ...example, "main.pleand": text }),
      /^`main\.pleand` of `files` is no text$/,
    );
  }
  assertThrows(
    () => things({ ...example, "main.pleand": HALF_OF_A_CHARACTER }),
    /^`main\.pleand` of `files` holds one half of a character/,
  );
  assertThrows(
    () => things({ ...example, [`${HALF_OF_A_CHARACTER}.pleand`]: "" }),
    /^a key of `files` holds one half of a character/,
  );
  assert.partialDeepStrictEqual(things(example), { kind: "things" });
});

test("a key of `files` that JSON leaves out", () => {
  const hidden = Object.defineProperty({ ...example }, "hidden.pleand", {
    value: "",
  });
  for (const files of [hidden, { ...example, [Symbol("main.pleand")]: "" }]) {
    assertThrows(() => things(files), /^`files` has a key that is a symbol/);
  }
});

test("an object without a prototype is a plain object", () => {
  assert.deepEqual(
    things(Object.assign(Object.create(null), example)),
    things(example),
  );
});

test("an error of the program while its argument is read reaches the program", () => {
  const files = {
    ...example,
    get "more.pleand"() {
      throw new RangeError("no text yet");
    },
  };
  assert.throws(() => things(files), {
    name: "RangeError",
    message: "no text yet",
  });
  assert.partialDeepStrictEqual(things(example), { kind: "things" });
});

test("answers of another form", () => {
  const cases = [
    [undefined, /^`answers` is no plain object$/],
    [{ delete: true }, /unknown field `delete`/],
    [{ agreesToDeletions: "yes" }, /"yes", expected a boolean.*agreesToDel/],
    [{ name: "Tees" }, /^`Tees` is no name of a migration/],
    [{ name: null }, /^`name` of `answers` cannot be `null`$/],
    [{ noOtherRename: 1 }, /`1`, expected a boolean.*noOtherRename/],
    [{ renames: {} }, /^`renames` of `answers` cannot be `object`$/],
    [{ renames: [{ from: "shop.a" }] }, /missing field `to`/],
    [
      { renames: [{ from: "shop.a", to: "shop.b", type: "Product" }] },
      /unknown field `type`/,
    ],
    [{ renames: [{ from: "shop", to: "shop.b" }] }, /^`shop` is no address/],
  ] as const;
  for (const [answers, message] of cases) {
    assertThrows(() => generate(example, answers), message);
  }
});

test("the message on long answers holds their end before the mistake alone", () => {
  const pair = { from: "shop.a", to: "shop.b" };
  const renames = Array.from({ length: 1000 }, () => pair);
  assertThrows(
    () => generate(example, { renames, agreesToDeletions: "yes" }),
    /^.{0,150}"agreesToDeletions":"yes"`$/,
  );
});

test("a value of the answers that JSON leaves out or changes", () => {
  const pair = { from: "shop.a", to: "shop.b" };
  const cases = [
    [{ name: () => "tees" }, /^`name` of `answers` cannot be `function`$/],
    [{ name: Symbol("tees") }, /^`name` of `answers` cannot be `symbol`$/],
    [{ name: 1n }, /^`name` of `answers` cannot be `bigint`$/],
    [new Map([["name", "tees"]]), /^`answers` is no plain object$/],
    [{ renames: [new Map(Object.entries(pair))] }, /is no plain object$/],
    [{ renames: [Object.values(pair)] }, /is no plain object$/],
    [
      { renames: [{ ...pair, type: () => "Product" }] },
      /^`type` of an item of a list of `answers` cannot be `function`$/,
    ],
  ] as const;
  for (const [answers, message] of cases) {
    assertThrows(() => generate(example, answers), message);
  }
});

test("a migration of another form", () => {
  const missing = new Array<unknown>();
  assertThrows(
    () => planAfter(example, ...missing),
    /^`migration` cannot be `undefined`$/,
  );
  assertThrows(
    () => planAfter(example, 1),
    /^`migration` is not of its form: .*`1`, expected a string/,
  );
});

test("an argument of another form beside a project with a fault", () => {
  const files = state("let a = missing\n");
  assert.partialDeepStrictEqual(things(files), { kind: "faults" });
  assertThrows(() => generate(files, { name: "Tees" }), /`Tees`/);
  assertThrows(() => planAfter(files, 1), /^`migration`/);
});
