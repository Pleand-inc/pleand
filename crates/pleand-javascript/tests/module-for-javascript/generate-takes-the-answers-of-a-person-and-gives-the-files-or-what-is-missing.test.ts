import assert from "node:assert/strict";
import { test } from "node:test";

import {
  categories,
  changedAfterTheFirstMigration,
  example,
  exampleBeforeItsSecondMigration,
  shopWith,
} from "pleand/crates/pleand-javascript/tests/projects";
import { generate } from "pleand/crates/pleand-javascript/tests/the-module";

const FROM_TOPS = { from: "shop.tops", to: "shop.top_wear" };

const topsRenamedAndShirtGone = changedAfterTheFirstMigration(
  shopWith(...categories({ tops: "A", shirt: "S" })),
  shopWith(...categories({ top_wear: "A" })),
);

test("a migration", () => {
  const paths = [
    "migrations/0002_tees.migration",
    "migrations/snapshot",
    "migrations/sum",
  ];
  assert.deepEqual(
    generate(exampleBeforeItsSecondMigration(), { name: "tees" }),
    {
      kind: "migration",
      name: "0002_tees",
      files: Object.fromEntries(paths.map((path) => [path, example[path]])),
    },
  );
});

test("nothing differs", () => {
  assert.deepEqual(generate(example, { name: "again" }), { kind: "nothing" });
});

test("answers that are missing, and the ones that settle them", () => {
  assert.deepEqual(generate(topsRenamedAndShirtGone, {}), {
    kind: "questions",
    needsAName: true,
    renames: [FROM_TOPS],
    deletions: ["shop.shirt"],
  });
  assert.deepEqual(
    generate(topsRenamedAndShirtGone, { name: "wear", noOtherRename: true }),
    {
      kind: "questions",
      needsAName: false,
      renames: [],
      deletions: ["shop.shirt", "shop.tops"],
    },
  );
  assert.partialDeepStrictEqual(
    generate(topsRenamedAndShirtGone, {
      name: "wear",
      renames: [FROM_TOPS],
      agreesToDeletions: true,
    }),
    { kind: "migration", name: "0002_wear" },
  );
});

test("a rename that cannot be one", () => {
  const ofAShirt = { from: "shop.shirt", to: "shop.top_wear" };
  const ofACap = { from: "shop.cap", to: "shop.hat" };
  assert.deepEqual(generate(example, { renames: [ofAShirt, ofACap] }), {
    kind: "refused",
    renames: [
      {
        ...ofAShirt,
        message:
          "`shop.shirt` cannot be renamed to `shop.top_wear`: the project still manages `shop.shirt`",
      },
      {
        ...ofACap,
        message:
          "`shop.cap` cannot be renamed to `shop.hat`: no migration made `shop.cap`",
      },
    ],
  });
});

test("two pairs that may be a rename", () => {
  const files = changedAfterTheFirstMigration(
    shopWith(...categories({ tops: "A", shirt: "S" })),
    shopWith(...categories({ top_wear: "A", basic_shirt: "S" })),
  );
  assert.deepEqual(generate(files, { name: "wear" }), {
    kind: "questions",
    needsAName: false,
    renames: [{ from: "shop.shirt", to: "shop.basic_shirt" }, FROM_TOPS],
    deletions: [],
  });
});

test("a rename that cannot be one, beside answers that are missing", () => {
  const files = changedAfterTheFirstMigration(
    shopWith(...categories({ tops: "A", shirt: "S" })),
    shopWith(...categories({ top_wear: "A", shirt: "S" })),
  );
  const refused = { from: "shop.shirt", to: "shop.top_wear" };
  assert.deepEqual(generate(files, { renames: [refused] }), {
    kind: "refused",
    renames: [
      {
        ...refused,
        message:
          "`shop.shirt` cannot be renamed to `shop.top_wear`: the project still manages `shop.shirt`",
      },
    ],
  });
});

test("boxes that are not ticked, and a name that is not written", () => {
  assert.deepEqual(
    generate(topsRenamedAndShirtGone, {
      name: undefined,
      renames: undefined,
      noOtherRename: false,
      agreesToDeletions: false,
    }),
    generate(topsRenamedAndShirtGone, {}),
  );
});
