import assert from "node:assert/strict";
import { test } from "node:test";

import {
  example,
  PROJECT,
  valueAt,
} from "pleand/crates/pleand-javascript/tests/projects";
import { things } from "pleand/crates/pleand-javascript/tests/the-module";

test("the example project", () => {
  const managed = valueAt(things(example), "things");
  assert.ok(typeof managed === "object" && managed !== null);
  assert.deepEqual(Object.keys(managed).toSorted(), [
    "shop.shirt",
    "shop.tee_L",
    "shop.tee_M",
    "shop.tee_S",
    "shop.tops",
  ]);
  assert.deepEqual(valueAt(managed, "shop.shirt"), {
    provider: "cafe24",
    type: "Product",
    fields: {
      code: { kind: "text", value: "SHIRT" },
      name: { kind: "text", value: "기본 셔츠" },
      price: { kind: "int", value: "13000" },
      category: { kind: "reference", value: "shop.tops" },
    },
  });
});

test("a project without a thing", () => {
  assert.deepEqual(things({ "project.pleand": PROJECT }), {
    kind: "things",
    things: {},
  });
});
