import assert from "node:assert/strict";
import { test } from "node:test";

import { type Kind, kindOf, plain } from "code-checks/values/kind";
import { type Place, place } from "code-checks/values/places";
import { count } from "code-checks/values/sets";
import { migrationsByHand } from "pleand/crates/pleand-javascript/tests/migrations-by-hand";
import {
  example,
  shopWith,
  state,
  valueAt,
} from "pleand/crates/pleand-javascript/tests/projects";
import {
  generate,
  planAfter,
  things,
} from "pleand/crates/pleand-javascript/tests/the-module";

const lineCount = kindOf(["lineCount"], count);
const levelCount = kindOf(["levelCount"], count);
const price = kindOf(["price"], count);

type LineCount = Kind<typeof lineCount>;
type LevelCount = Kind<typeof levelCount>;
type Price = Kind<typeof price>;

const PARTS = 200_000;
const ITEMS = lineCount.of(10_000);
const PRODUCTS = 100_000;
const MIGRATIONS = 10_000;

const TOO_DEEP = "the text is nested too deep: 256 levels at most";

const CHAIN =
  "range(0, 1000000).fold(Link { }, |link, n| Link { next: Some(link) })";

const thingsOfTheExample = things(example);

function lines(length: LineCount, line: (here: Place, next: Place) => string) {
  return Array.from(
    { length: plain(length) },
    (_, index) => `${line(place.of(index), place.of(index + 1))}\n`,
  ).join("");
}

function assertTheNextCallAnswers() {
  assert.partialDeepStrictEqual(thingsOfTheExample, { kind: "things" });
  assert.deepEqual(things(example), thingsOfTheExample);
}

function answersOfEachFunction(main: string) {
  const files = state(main);
  return [
    () => things(files),
    () => generate(files, {}),
    () => planAfter(files, null),
  ].map((call) => {
    const answer = call();
    assertTheNextCallAnswers();
    return answer;
  });
}

function assertOneFault(answer: unknown, message: string) {
  assert.partialDeepStrictEqual(answer, {
    kind: "faults",
    faults: [{ file: "main.pleand", message }],
  });
  assert.equal(valueAt(answer, "faults", "length"), 1);
}

function assertFaultOfEachFunction(main: string, message: string) {
  for (const answer of answersOfEachFunction(main)) {
    assertOneFault(answer, message);
  }
}

function assertNoFaultOfEachFunction(main: string) {
  assert.deepEqual(
    answersOfEachFunction(main).map((answer) => valueAt(answer, "kind")),
    ["things", "nothing", "plan"],
  );
}

for (const [part, row] of [
  [" + b", `b${" + b".repeat(PARTS)}`],
  [".x", `b${".x".repeat(PARTS)}`],
  ["()", `b${"()".repeat(PARTS)}`],
  [".m()", `b${".m()".repeat(PARTS)}`],
  ["(", `${"(".repeat(PARTS)}1${")".repeat(PARTS)}`],
  ["!", `${"!".repeat(PARTS)}b`],
] as const) {
  test(`a row and a nesting of 200,000 parts: ${part}`, () => {
    assertFaultOfEachFunction(`let a = ${row}\nlet b = 1\n`, TOO_DEEP);
  });
}

test("a file that is long and not deep", () => {
  assertNoFaultOfEachFunction(`let a = [${"1,".repeat(PARTS)}]\n`);
});

test("a type that doubles with each line", () => {
  const doublings = lines(
    lineCount.of(100),
    (here, next) => `let a${plain(next)} = (a${plain(here)}, a${plain(here)})`,
  );
  assertNoFaultOfEachFunction(
    `let a0 = (1, 1)\n${doublings}let same = a100 == a100\n`,
  );
});

test("10,000 items that each name the next", () => {
  const items = lines(
    ITEMS,
    (here, next) => `let a${plain(here)} = a${plain(next)}`,
  );
  assertNoFaultOfEachFunction(`${items}let a10000 = 1\n`);
});

test("10,000 types that each hold the next", () => {
  const types = lines(
    ITEMS,
    (here, next) => `struct A${plain(here)} { next: A${plain(next)} }`,
  );
  assertNoFaultOfEachFunction(
    `${types}struct A10000 { last: Int }\nfn same(one: A0, other: A0) -> Bool { one == other }\n`,
  );
});

test("a project that asks for too much", () => {
  assertFaultOfEachFunction(
    "let a = range(1, 9000000000000000000)\n",
    "the evaluation of the project holds more than 10,000,000 values",
  );
});

for (const [name, rest] of [
  [
    "a value of 1,000,000 levels",
    `let other = ${CHAIN}\nlet same = chain == other\n`,
  ],
  [
    "a recursion of 1,000,000 calls",
    "fn depth(link: Link) -> Int { match link.next { None => 0, Some(next) => 1 + depth(next) } }\nlet deep = depth(chain)\n",
  ],
] as const) {
  test(name, () => {
    assertNoFaultOfEachFunction(
      `struct Link { next: Option<Link> }\nlet chain = ${CHAIN}\n${rest}`,
    );
  });
}

function nested(levels: LevelCount) {
  const depth = plain(levels);
  return state(`let a = ${"(".repeat(depth)}1${")".repeat(depth)}\n`);
}

test("a text at the deepest level", () => {
  assert.deepEqual(things(nested(levelCount.of(256))), {
    kind: "things",
    things: {},
  });
  assertOneFault(things(nested(levelCount.of(257))), TOO_DEEP);
});

function product(code: string, cost: Price) {
  return `{ code: "${code}", name: "${code}", price: ${plain(cost)} }`;
}

function entryOf(where: Place) {
  return `p${String(plain(where)).padStart(6, "0")}`;
}

test("a migration of 100,000 changed prices", () => {
  const entries = Array.from({ length: PRODUCTS }, (_, index) =>
    entryOf(place.of(index)),
  );
  const makings = entries.map(
    (entry) => `create shop.${entry} Product ${product(entry, price.of(1))}`,
  );
  const before = entries.map(
    (entry) => `shop.${entry} cafe24::Product ${product(entry, price.of(1))}\n`,
  );
  const files = {
    ...shopWith(
      ...entries.map(
        (entry) => `${entry}: cafe24::Product ${product(entry, price.of(2))}`,
      ),
    ),
    ...migrationsByHand(
      [{ name: "0001_first", operations: makings.join("\n") }],
      before.join(""),
    ),
  };
  assert.partialDeepStrictEqual(generate(files, { name: "next" }), {
    kind: "migration",
    name: "0002_next",
  });
  assertTheNextCallAnswers();
});

function migrationOfThePrice(cost: Price) {
  const amount = plain(cost);
  return {
    name: `${String(amount + 1).padStart(4, "0")}_price`,
    operations:
      amount === 0
        ? `create shop.a Product ${product("A", cost)}`
        : `update shop.a { price: ${amount - 1} => ${amount} }`,
  };
}

test("a plan over 10,000 migrations", () => {
  const last = product("A", price.of(MIGRATIONS - 1));
  const files = {
    ...shopWith(`a: cafe24::Product ${last}`),
    ...migrationsByHand(
      Array.from({ length: MIGRATIONS }, (_, index) =>
        migrationOfThePrice(price.of(index)),
      ),
      `shop.a cafe24::Product ${last}\n`,
    ),
  };
  const plan = planAfter(files, null);
  assert.equal(valueAt(plan, "operationsOneByOne"), MIGRATIONS);
  assert.equal(valueAt(plan, "operations", "length"), 1);
  assert.partialDeepStrictEqual(valueAt(plan, "operations", "0"), {
    kind: "create",
    fields: { price: { kind: "int", value: "9999" } },
  });
  assertTheNextCallAnswers();
});

test("a migration that is deep", () => {
  const files = {
    ...shopWith('a: cafe24::Category { name: "A" }'),
    ...migrationsByHand(
      [
        {
          name: "0001_first",
          operations: `create shop.a Category { name: ${"(".repeat(PARTS)}"A" }`,
        },
      ],
      'shop.a cafe24::Category { name: "A" }\n',
    ),
  };
  const answer = planAfter(files, null);
  assert.partialDeepStrictEqual(answer, {
    kind: "faults",
    faults: [{ file: "migrations/0001_first.migration" }],
  });
  assert.equal(valueAt(answer, "faults", "length"), 1);
  assertTheNextCallAnswers();
});
