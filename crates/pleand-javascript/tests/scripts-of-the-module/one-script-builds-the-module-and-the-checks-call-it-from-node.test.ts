import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { after, test } from "node:test";

const repository = join(import.meta.dirname, "../../../..");
const folder = mkdtempSync(join(tmpdir(), "pleand-scripts-"));
const checkout = join(folder, "checkout");
const target = join(checkout, "target");
const folderOfTheModule = join(target, "javascript");
const folderOfTheTool = join(target, "wasm-bindgen-cli");
const tool = join(folderOfTheTool, "bin", "wasm-bindgen");
const cargoFolder = join(folder, "cargo-of-a-person");
const programs = join(cargoFolder, "bin");

const FILES_OF_THE_MODULE = [
  "pleand.d.ts",
  "pleand.js",
  "pleand_bg.wasm",
  "pleand_bg.wasm.d.ts",
];
const OTHER_VERSION = "0.0.1";
const MOST_BYTES_OF_AN_OUTPUT = 2 ** 28;
const TARGET_OF_RUST = "wasm32-unknown-unknown";

function outputOf(command: string, words: string[]) {
  const { status, stdout, stderr } = spawnSync(command, words, {
    cwd: checkout,
    encoding: "utf8",
  });
  assert.equal(status, 0, stderr);
  return stdout.trim();
}

function copyTheRepository() {
  mkdirSync(checkout);
  const words = ["--cached", "--others", "--exclude-standard", "-z"];
  const files = outputOf("git", ["-C", repository, "ls-files", ...words])
    .split("\0")
    .filter((file) => file !== "")
    .filter((file) => existsSync(join(repository, file)))
    .filter((file) => statSync(join(repository, file)).isFile());
  for (const file of files) {
    cpSync(join(repository, file), join(checkout, file));
  }
  outputOf("git", ["init", "--quiet"]);
  outputOf("git", ["add", "--all"]);
}

function runTheScript(name: string, variables: Record<string, string> = {}) {
  const { status, stdout, stderr } = spawnSync(
    process.execPath,
    ["--run", name],
    {
      cwd: checkout,
      encoding: "utf8",
      maxBuffer: MOST_BYTES_OF_AN_OUTPUT,
      env: {
        ...process.env,
        CARGO_HOME: cargoFolder,
        CARGO_TARGET_DIR: join(folder, "built"),
        PATH: [programs, process.env.PATH].join(delimiter),
        NODE_TEST_CONTEXT: undefined,
        ...variables,
      },
    },
  );
  return { status, output: `${stdout}${stderr}` };
}

function assertEndsWithZero(name: string, variables?: Record<string, string>) {
  const { status, output } = runTheScript(name, variables);
  assert.equal(status, 0, output);
}

function assertEndsWithAnother(
  name: string,
  told: RegExp,
  variables?: Record<string, string>,
) {
  const { status, output } = runTheScript(name, variables);
  assert.notEqual(status, 0, output);
  assert.match(output, told);
}

function assertTheModuleIsThere() {
  assert.deepEqual(
    readdirSync(folderOfTheModule).toSorted(),
    FILES_OF_THE_MODULE,
  );
}

function assertNoModuleIsThere() {
  assert.equal(existsSync(folderOfTheModule), false);
}

function versionInTheLockFile() {
  const id = outputOf("cargo", ["pkgid", "--locked", "wasm-bindgen"]);
  return id.split("@").at(-1);
}

function assertTheToolHasTheVersionOfTheLockFile() {
  assert.equal(
    outputOf(tool, ["--version"]),
    `wasm-bindgen ${versionInTheLockFile()}`,
  );
}

function writeAProgram(file: string, line: string) {
  mkdirSync(join(file, ".."), { recursive: true });
  writeFileSync(file, `#!/bin/sh\n${line}\n`);
  chmodSync(file, 0o755);
}

function withAChange(
  file: string,
  change: (text: string) => string,
  act: () => void,
) {
  const path = join(checkout, file);
  const text = readFileSync(path, "utf8");
  assert.notEqual(change(text), text);
  writeFileSync(path, change(text));
  try {
    act();
  } finally {
    writeFileSync(path, text);
  }
}

function rustWithoutTheTarget() {
  const sysroot = join(folder, "sysroot");
  const given = outputOf("rustc", ["--print", "sysroot"]);
  mkdirSync(join(sysroot, "lib"), { recursive: true });
  cpSync(join(given, "lib", "rustlib"), join(sysroot, "lib", "rustlib"), {
    recursive: true,
    filter: (path) => !path.endsWith(TARGET_OF_RUST),
  });
  const rustc = join(folder, "rustc-without-the-target");
  writeAProgram(rustc, `exec rustc --sysroot '${sysroot}' "$@"`);
  return rustc;
}

function makeTheCargoFolder() {
  mkdirSync(programs, { recursive: true });
  symlinkSync(
    join(process.env.CARGO_HOME ?? join(homedir(), ".cargo"), "registry"),
    join(cargoFolder, "registry"),
  );
}

function programsOfThePerson() {
  return readdirSync(programs).map((name) => [
    name,
    readFileSync(join(programs, name), "utf8"),
  ]);
}

copyTheRepository();
makeTheCargoFolder();

after(() => {
  rmSync(folder, { recursive: true });
});

test("a checkout without a folder `target`", () => {
  assert.equal(existsSync(target), false);
  const before = outputOf("git", ["status", "--porcelain"]);
  assertEndsWithZero("javascript:build");
  assertTheModuleIsThere();
  assert.equal(outputOf("git", ["status", "--porcelain"]), before);
});

test("a build that fails after one that did not", () => {
  assertEndsWithZero("javascript:build");
  assertTheModuleIsThere();
  withAChange(
    "crates/pleand-project/src/lib.rs",
    (text) => `${text}\ncompile_error!("a change that does not compile");\n`,
    () => {
      assertEndsWithAnother(
        "javascript:build",
        /a change that does not compile/,
      );
    },
  );
  assertNoModuleIsThere();
});

test("a Rust without the target", () => {
  assertEndsWithZero("javascript:build");
  assertEndsWithAnother(
    "javascript:build",
    /Rust lacks the target wasm32-unknown-unknown/,
    {
      RUSTC: rustWithoutTheTarget(),
    },
  );
  assertNoModuleIsThere();
});

test("another version of `wasm-bindgen-cli` in `target`", () => {
  rmSync(folderOfTheTool, { recursive: true, force: true });
  writeAProgram(tool, `echo wasm-bindgen ${OTHER_VERSION}`);
  assertEndsWithZero("javascript:build");
  assertTheModuleIsThere();
  assertTheToolHasTheVersionOfTheLockFile();
});

test("another version of `wasm-bindgen-cli` in the Cargo folder of the person", () => {
  rmSync(folderOfTheTool, { recursive: true, force: true });
  writeAProgram(
    join(programs, "wasm-bindgen"),
    `echo wasm-bindgen ${OTHER_VERSION}`,
  );
  const before = programsOfThePerson();
  assertEndsWithZero("javascript:build");
  assert.deepEqual(programsOfThePerson(), before);
  assertTheModuleIsThere();
  assertTheToolHasTheVersionOfTheLockFile();
});

test("a change that a test of this spec refuses", () => {
  assertEndsWithZero("javascript:check");
  withAChange(
    "crates/pleand-javascript/src/value.rs",
    (text) => text.replace("number.to_string()", "String::new()"),
    () => {
      assertEndsWithAnother(
        "javascript:check",
        /✖ the example project|not ok .* the example project/,
      );
    },
  );
  assertEndsWithZero("javascript:check");
});
