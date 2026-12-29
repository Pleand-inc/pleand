import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";

const repository = join(import.meta.dirname, "..");
const target = join(repository, "target");
const folderOfTheModule = join(target, "javascript");
const folderOfTheTool = join(target, "wasm-bindgen-cli");
const tool = join(folderOfTheTool, "bin", "wasm-bindgen");

const TARGET_OF_RUST = "wasm32-unknown-unknown";
const PACKAGE_OF_WASM_BINDGEN =
  /^name = "wasm-bindgen"\r?\nversion = "(?<version>[^"]+)"$/m;

function run(command: string, words: string[]) {
  const { error, status } = spawnSync(command, words, {
    cwd: repository,
    stdio: "inherit",
  });
  if (error !== undefined) {
    throw error;
  }
  if (status !== 0) {
    throw new Error(`${command} ${words[0]} did not end with 0`);
  }
}

function versionInTheLockFile() {
  const lockFile = readFileSync(join(repository, "Cargo.lock"), "utf8");
  const version = PACKAGE_OF_WASM_BINDGEN.exec(lockFile)?.groups?.version;
  if (version === undefined) {
    throw new Error("Cargo.lock holds no wasm-bindgen");
  }
  return version;
}

function versionOfTheTool() {
  const { stdout } = spawnSync(tool, ["--version"], { encoding: "utf8" });
  return stdout?.trim().split(" ").at(-1);
}

function putTheToolIntoTheTarget(version: string) {
  if (versionOfTheTool() === version) {
    return;
  }
  run("cargo", [
    "install",
    "wasm-bindgen-cli",
    "--version",
    version,
    "--locked",
    "--force",
    "--root",
    folderOfTheTool,
  ]);
}

function askForTheTargetOfRust() {
  const { stdout } = spawnSync(
    process.env.RUSTC ?? "rustc",
    ["--print", "target-libdir", "--target", TARGET_OF_RUST],
    { encoding: "utf8" },
  );
  if (!existsSync(stdout?.trim() ?? "")) {
    throw new Error(
      `Rust lacks the target ${TARGET_OF_RUST}. This puts it there: rustup target add ${TARGET_OF_RUST}`,
    );
  }
}

function buildTheCrate() {
  run("cargo", [
    "build",
    "--release",
    "--locked",
    "--package",
    "pleand-javascript",
    "--target",
    TARGET_OF_RUST,
    "--target-dir",
    target,
  ]);
}

function writeTheModule() {
  run(tool, [
    join(target, TARGET_OF_RUST, "release", "pleand_javascript.wasm"),
    "--target",
    "web",
    "--out-dir",
    folderOfTheModule,
    "--out-name",
    "pleand",
  ]);
}

try {
  rmSync(folderOfTheModule, { recursive: true, force: true });
  askForTheTargetOfRust();
  buildTheCrate();
  putTheToolIntoTheTarget(versionInTheLockFile());
  writeTheModule();
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
}
