/**
 * The parts of Node.js the tests of the generated contracts use, loaded by specifiers the type
 * checker does not resolve (the browser application has no Node types).
 */

/** The part of `node:fs` these tests use. */
export interface FileSystem {
  readonly readFileSync: (path: URL) => Uint8Array;
  readonly readdirSync: (path: URL) => string[];
  readonly statSync: (path: URL) => { isDirectory(): boolean };
}

/** The outcome of a program run to its end. */
export interface Run {
  /** The exit status. */
  readonly status: number | null;
  /** What it wrote on standard error. */
  readonly stderr: string;
}

/** The part of `node:child_process` these tests use. */
interface ChildProcess {
  readonly spawnSync: (
    command: string,
    arguments_: readonly string[],
    options: { readonly cwd: URL; readonly encoding: "utf8" },
  ) => Run;
}

/** The part of `node:process` these tests use. */
interface Process {
  readonly execPath: string;
}

/** Whether `value` is an object holding a function under each of `names`. */
function hasFunctions(value: unknown, names: readonly string[]): boolean {
  return (
    typeof value === "object" &&
    value !== null &&
    names.every((name) => name in value && typeof Reflect.get(value, name) === "function")
  );
}

/** Whether `value` has the functions of [`FileSystem`]. */
function isFileSystem(value: unknown): value is FileSystem {
  return hasFunctions(value, ["readFileSync", "readdirSync", "statSync"]);
}

/** Whether `value` has the function of [`ChildProcess`]. */
function isChildProcess(value: unknown): value is ChildProcess {
  return hasFunctions(value, ["spawnSync"]);
}

/** Whether `value` has the path of the running Node.js. */
function isProcess(value: unknown): value is Process {
  return (
    typeof value === "object" &&
    value !== null &&
    "execPath" in value &&
    typeof value.execPath === "string"
  );
}

/** `node:fs`. */
export async function fileSystem(): Promise<FileSystem> {
  const specifier = "node:fs";
  const loaded: unknown = await import(specifier);
  if (!isFileSystem(loaded)) {
    throw new Error("node:fs is not available");
  }
  return loaded;
}

/** The address of `path`, relative to the root of the repository. */
export function inRepository(path: string): URL {
  return new URL(`../../../${path}`, import.meta.url);
}

/** The text of the UTF-8 file at `path`, relative to the root of the repository. */
export async function textOf(path: string): Promise<string> {
  const files = await fileSystem();
  return new TextDecoder().decode(files.readFileSync(inRepository(path)));
}

/** Runs `node` with `arguments_` in the folder `browser/`, to its end. */
export async function runNode(arguments_: readonly string[]): Promise<Run> {
  const processSpecifier = "node:process";
  const childSpecifier = "node:child_process";
  const process: unknown = await import(processSpecifier);
  const child: unknown = await import(childSpecifier);
  if (!isProcess(process) || !isChildProcess(child)) {
    throw new Error("node:process or node:child_process is not available");
  }
  return child.spawnSync(process.execPath, arguments_, {
    cwd: inRepository("browser/"),
    encoding: "utf8",
  });
}

/** The arguments of the generator in `browser/package.json`: the test schemas it also generates. */
export const TEST_SCHEMA_ARGUMENTS = [
  "tests/contracts/schemas",
  "../crates/contracts/build/test_schemas",
] as const;
