import assert from "node:assert/strict";
import { test } from "node:test";

import {
  categories,
  example,
  filesOf,
  migrated,
  PROJECT,
  shopWith,
  valueAt,
} from "pleand/crates/pleand-javascript/tests/projects";
import {
  generate,
  planAfter,
} from "pleand/crates/pleand-javascript/tests/the-module";

const product = (entry: string, stock: string) =>
  `${entry}: cafe24::Product { code: "${entry}", name: "${entry}", price: 1${stock} }`;

const stockOf = (value: string) => ({ kind: "int", value });

test("the makings and the change of the example project", () => {
  const plan = planAfter(example, "0001_first");
  assert.partialDeepStrictEqual(plan, {
    kind: "plan",
    migrations: ["0002_tees"],
    operationsOneByOne: 4,
  });
  assert.equal(valueAt(plan, "operations", "length"), 4);
  assert.deepEqual(valueAt(plan, "operations", "0"), {
    kind: "create",
    address: "shop.tee_S",
    type: "Product",
    sent: true,
    fields: {
      code: { kind: "text", value: "TEE-S" },
      name: { kind: "text", value: "티셔츠 S" },
      price: { kind: "int", value: "9000" },
      category: { kind: "reference", value: "shop.tops" },
    },
  });
  assert.deepEqual(valueAt(plan, "operations", "3"), {
    kind: "update",
    address: "shop.shirt",
    type: "Product",
    sent: true,
    changes: {
      price: {
        before: { kind: "int", value: "12000" },
        after: { kind: "int", value: "13000" },
      },
    },
  });
});

test("a rename, a field that is no longer managed and a deletion", () => {
  const first = migrated(
    shopWith(
      ...categories({ a: "A", f: "F" }),
      product("held", ", stock: 40"),
      product("free", ""),
    ),
    "first",
  );
  const files = {
    ...first,
    ...shopWith(
      ...categories({ b: "A" }),
      product("held", ""),
      product("free", ", stock: 7"),
    ),
  };
  const migration = generate(files, {
    name: "second",
    renames: [{ from: "shop.a", to: "shop.b" }],
    agreesToDeletions: true,
  });
  const plan = planAfter({ ...files, ...filesOf(migration) }, "0001_first");
  assert.deepEqual(valueAt(plan, "operations"), [
    {
      kind: "rename",
      address: "shop.b",
      type: "Category",
      sent: false,
      from: "shop.a",
    },
    {
      kind: "update",
      address: "shop.held",
      type: "Product",
      sent: false,
      changes: { stock: { before: stockOf("40"), after: null } },
    },
    {
      kind: "update",
      address: "shop.free",
      type: "Product",
      sent: true,
      changes: { stock: { before: null, after: stockOf("7") } },
    },
    {
      kind: "delete",
      address: "shop.f",
      type: "Category",
      sent: true,
      fields: { name: { kind: "text", value: "F" } },
    },
  ]);
});

test("no migration before, none after and one that is not there", () => {
  const plan = planAfter(example, null);
  assert.partialDeepStrictEqual(plan, {
    kind: "plan",
    migrations: ["0001_first", "0002_tees"],
    operationsOneByOne: 6,
  });
  assert.equal(valueAt(plan, "operations", "length"), 5);
  assert.deepEqual(planAfter(example, "0002_tees"), {
    kind: "plan",
    migrations: [],
    operationsOneByOne: 0,
    operations: [],
  });
  assert.deepEqual(planAfter(example, "nothing"), {
    kind: "unknownMigration",
    last: "0002_tees",
  });
  assert.deepEqual(planAfter({ "project.pleand": PROJECT }, "0001_first"), {
    kind: "unknownMigration",
    last: null,
  });
});
