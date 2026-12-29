import { createHash } from "node:crypto";

import type { Texts } from "pleand/crates/pleand-javascript/tests/projects";

export type MigrationByHand = { name: string; operations: string };

function hashAfter(hash: string, name: string, text: string) {
  return createHash("sha256").update(`${hash}\n${name}\n${text}`).digest("hex");
}

export function migrationsByHand(
  migrations: MigrationByHand[],
  thingsAfterwards: string,
) {
  const files = new Map<string, string>();
  const lines = new Array<string>();
  let last = "nothing";
  let hash = "";
  for (const { name, operations } of migrations) {
    const text = `migration ${name}\nafter ${last}\n\n${operations}\n` as const;
    hash = hashAfter(hash, name, text);
    files.set(`migrations/${name}.migration`, text);
    lines.push(`${name} ${hash}\n`);
    last = name;
  }
  const snapshot = `snapshot ${last}\n\n${thingsAfterwards}` as const;
  lines.push(`snapshot ${hashAfter(hash, "snapshot", snapshot)}\n`);
  return {
    ...Object.fromEntries(files),
    "migrations/snapshot": snapshot,
    "migrations/sum": lines.join(""),
  } satisfies Texts;
}
