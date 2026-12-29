import assert from "node:assert/strict";
import { test } from "node:test";

import { migrationsByHand } from "pleand/crates/pleand-javascript/tests/migrations-by-hand";
import {
  changed,
  example,
  shopWith,
  valueAt,
} from "pleand/crates/pleand-javascript/tests/projects";
import {
  planAfter,
  things,
} from "pleand/crates/pleand-javascript/tests/the-module";

const THING_WITH_EACH_KIND =
  'shop.odd Product { code: "a \\"quoted\\" \\{word\\}\\nand a line", price: 9223372036854775807, stock: -4, app: secret("KEY"), category: shop.tops }';

const priceOf = (value: string) => ({ kind: "int", value });

test("a value of each kind", () => {
  const files = {
    ...shopWith('tops: cafe24::Category { name: "A" }'),
    ...migrationsByHand(
      [
        {
          name: "0001_first",
          operations: `create shop.tops Category { name: "A" }\ncreate ${THING_WITH_EACH_KIND}`,
        },
        { name: "0002_less", operations: `delete ${THING_WITH_EACH_KIND}` },
      ],
      'shop.tops cafe24::Category { name: "A" }\n',
    ),
  };
  assert.deepEqual(planAfter(files, "0001_first"), {
    kind: "plan",
    migrations: ["0002_less"],
    operationsOneByOne: 1,
    operations: [
      {
        kind: "delete",
        address: "shop.odd",
        type: "Product",
        sent: true,
        fields: {
          code: { kind: "text", value: 'a "quoted" {word}\nand a line' },
          price: { kind: "int", value: "9223372036854775807" },
          stock: { kind: "int", value: "-4" },
          app: { kind: "secret", value: "KEY" },
          category: { kind: "reference", value: "shop.tops" },
        },
      },
    ],
  });
});

test("the values of a thing, of a making and of a change", () => {
  const fields = {
    name: { kind: "text", value: "기본 셔츠" },
    price: priceOf("13000"),
    category: { kind: "reference", value: "shop.tops" },
  };
  assert.partialDeepStrictEqual(
    valueAt(things(example), "things", "shop.shirt"),
    { fields },
  );
  assert.partialDeepStrictEqual(
    valueAt(planAfter(example, null), "operations"),
    [{ kind: "create", address: "shop.shirt", fields }],
  );
  assert.partialDeepStrictEqual(
    valueAt(planAfter(example, "0001_first"), "operations"),
    [
      {
        kind: "update",
        address: "shop.shirt",
        changes: {
          price: { before: priceOf("12000"), after: priceOf("13000") },
        },
      },
    ],
  );
});

test("a field that holds `false`", () => {
  const files = changed(example, "main.pleand", [
    "price: 13000,",
    "price: 13000, display: true, selling: false,",
  ]);
  assert.partialDeepStrictEqual(
    valueAt(things(files), "things", "shop.shirt", "fields"),
    {
      display: { kind: "bool", value: true },
      selling: { kind: "bool", value: false },
    },
  );
});
