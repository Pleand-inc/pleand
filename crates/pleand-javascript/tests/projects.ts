import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { generate } from "pleand/crates/pleand-javascript/tests/the-module";

export type Texts = Record<string, string>;

const folderOfTheExample = join(import.meta.dirname, "../../../examples/shop");

const PATHS_OF_THE_EXAMPLE = [
  "main.pleand",
  "project.pleand",
  "migrations/0001_first.migration",
  "migrations/0002_tees.migration",
  "migrations/snapshot",
  "migrations/sum",
];

const STATE_OF_THE_FIRST_MIGRATION = `let tops = cafe24::Category { name: "상의" }
manage shop {
  tops,
  shirt: cafe24::Product { code: "SHIRT", name: "기본 셔츠", price: 12000, category: tops },
}
`;

export const PROJECT =
  'environment develop { records: postgres(secret("A")), shop: cafe24::Shop { mall: "m", app: secret("B") } }\n';

export const example = Object.fromEntries(
  PATHS_OF_THE_EXAMPLE.map((path) => [
    path,
    readFileSync(join(folderOfTheExample, path), "utf8"),
  ]),
) satisfies Texts;

function isAnObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

export function valueAt(answer: unknown, ...keys: string[]) {
  return keys.reduce((value, key) => {
    assert.ok(isAnObject(value) && key in value, `no \`${key}\``);
    return value[key];
  }, answer);
}

export function filesOf(answer: unknown) {
  const files = valueAt(answer, "files");
  assert.ok(isAnObject(files), "no files");
  return Object.fromEntries(
    Object.entries(files).map(([path, text]) => [path, String(text)]),
  ) satisfies Texts;
}

export function changed(texts: Texts, path: string, part: [string, string]) {
  const text = texts[path] ?? "";
  const [before, after] = part;
  assert.equal(text.split(before).length, 2, `${before} in ${path}`);
  return { ...texts, [path]: text.replace(before, () => after) };
}

export function state(main: string) {
  return { "project.pleand": PROJECT, "main.pleand": main } satisfies Texts;
}

export function shopWith(...entries: string[]) {
  return state(`manage shop {\n${entries.join(",\n")}\n}\n`);
}

export function categories(names: Texts) {
  return Object.entries(names).map(
    ([entry, name]) =>
      `${entry}: cafe24::Category { name: "${name}" }` as const,
  );
}

export function migrated(texts: Texts, name: string) {
  return { ...texts, ...filesOf(generate(texts, { name })) };
}

export function changedAfterTheFirstMigration(before: Texts, after: Texts) {
  return { ...migrated(before, "first"), ...after };
}

export function exampleBeforeItsSecondMigration() {
  const first = migrated(
    {
      "project.pleand": example["project.pleand"] ?? "",
      "main.pleand": STATE_OF_THE_FIRST_MIGRATION,
    },
    "first",
  );
  return { ...first, "main.pleand": example["main.pleand"] ?? "" };
}
