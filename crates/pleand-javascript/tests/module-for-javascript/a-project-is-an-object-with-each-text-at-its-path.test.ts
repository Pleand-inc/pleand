import assert from "node:assert/strict";
import { test } from "node:test";

import {
  changed,
  example,
  filesOf,
  valueAt,
} from "pleand/crates/pleand-javascript/tests/projects";
import {
  generate,
  planAfter,
  things,
} from "pleand/crates/pleand-javascript/tests/the-module";

test("the files of the next migration put beside the others", () => {
  const files = changed(example, "main.pleand", ["13000", "14000"]);
  const migration = generate(files, { name: "price" });
  const plan = planAfter({ ...files, ...filesOf(migration) }, "0002_tees");
  assert.deepEqual(plan, {
    kind: "plan",
    migrations: ["0003_price"],
    operationsOneByOne: 1,
    operations: [
      {
        kind: "update",
        address: "shop.shirt",
        type: "Product",
        sent: true,
        changes: {
          price: {
            before: { kind: "int", value: "13000" },
            after: { kind: "int", value: "14000" },
          },
        },
      },
    ],
  });
});

test("the same files in two orders", () => {
  const reversed = Object.fromEntries(Object.entries(example).toReversed());
  assert.deepEqual(things(reversed), things(example));
  assert.deepEqual(generate(reversed, {}), generate(example, {}));
  assert.deepEqual(planAfter(reversed, null), planAfter(example, null));
});

test("a text with letters of Korean, a character outside the first 65,536 and the ends of line of Windows", () => {
  const files = changed(example, "main.pleand", ["기본 셔츠", "셔츠 👕"]);
  const main = files["main.pleand"].replaceAll("\n", "\r\n");
  assert.deepEqual(
    valueAt(
      things({ ...files, "main.pleand": main }),
      "things",
      "shop.shirt",
      "fields",
      "name",
    ),
    { kind: "text", value: "셔츠 👕" },
  );
});
