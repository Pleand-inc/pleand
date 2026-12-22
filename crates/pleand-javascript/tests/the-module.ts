import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

export const folderOfTheModule = join(
  import.meta.dirname,
  "../../../target/javascript",
);

const NAMES = ["initSync", "things", "generate", "planAfter"] as const;

type Module = Record<(typeof NAMES)[number], (...words: unknown[]) => unknown>;

function isTheModule(value: unknown): value is Module {
  return (
    typeof value === "object" &&
    value !== null &&
    NAMES.every((name) => typeof Reflect.get(value, name) === "function")
  );
}

function theModuleIn(imported: unknown) {
  if (!isTheModule(imported)) {
    throw new Error(`the module lacks one of ${NAMES.join(", ")}`);
  }
  return imported;
}

export function bytesOfTheModule() {
  return readFileSync(join(folderOfTheModule, "pleand_bg.wasm"));
}

export async function moduleWithoutItsBytes(instance: string) {
  const address = pathToFileURL(join(folderOfTheModule, "pleand.js"));
  address.search = instance;
  return theModuleIn(await import(address.href));
}

export async function loadedModule(instance: string) {
  const loaded = await moduleWithoutItsBytes(instance);
  loaded.initSync({ module: bytesOfTheModule() });
  return loaded;
}

export const { things, generate, planAfter } =
  await loadedModule("of-the-tests");
