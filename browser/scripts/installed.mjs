// @ts-check
/**
 * Finishes the web manifest of the built application (IDY-1.6). The build gives each file of the
 * application a name with its hash (ADM-8.7) but does not read the manifest, so the icons it names
 * are copied here beside it, byte for byte, each with its hash, and the manifest names them so. Its
 * own bytes change with that, so its hash is taken again. The same files give the same bytes
 * (ENG-4.1).
 */

/**
 * @typedef {{
 *   existsSync(path: string): boolean,
 *   readdirSync(path: string): string[],
 *   readFileSync(path: string | URL): Uint8Array,
 *   writeFileSync(path: string, bytes: Uint8Array | string): void,
 *   rmSync(path: string): void,
 * }} FileSystem
 * @typedef {{ createHash(name: string): {
 *   update(bytes: Uint8Array): { digest(form: "base64url"): string } } }} Hashes
 * @typedef {{ icons: { src: string }[] }} WebManifest
 */

/** The folder of the files of the logo. */
const LOGO = new URL("../src/icons/logo/", import.meta.url);

/** The documents of the build that name the manifest: the entry, and the list of its files. */
const NAMING = ["index.html", "manifest.json"];

/** The end of the name of a web manifest. */
const MANIFEST_SUFFIX = ".webmanifest";

/** How many characters of the hash a name holds, as those the build gives. */
const HASH_LENGTH = 8;

/** The modules of Node.js, by specifiers the type checker does not resolve. */
const SPECIFIERS = { files: "node:fs", hashes: "node:crypto" };

/** @type {FileSystem} */
const files = await import(SPECIFIERS.files);

/** @type {Hashes} */
const hashes = await import(SPECIFIERS.hashes);

/**
 * The name `name` with the hash of `bytes` before its last dot.
 *
 * @param {string} name
 * @param {Uint8Array} bytes
 * @returns {string}
 */
function hashed(name, bytes) {
  const hash = hashes.createHash("sha256").update(bytes).digest("base64url").slice(0, HASH_LENGTH);
  const dot = name.lastIndexOf(".");
  return `${name.slice(0, dot)}-${hash}${name.slice(dot)}`;
}

/**
 * Finishes the web manifest of the application built in `folder`; does nothing without one.
 *
 * @param {string} folder
 * @returns {void}
 */
export function finishManifest(folder) {
  const assets = `${folder}/assets`;
  const built = files.existsSync(assets)
    ? files.readdirSync(assets).find((name) => name.endsWith(MANIFEST_SUFFIX))
    : undefined;
  if (built === undefined) {
    return;
  }
  /** @type {WebManifest} */
  const manifest = JSON.parse(new TextDecoder().decode(files.readFileSync(`${assets}/${built}`)));
  const icons = manifest.icons.map((icon) => {
    const bytes = files.readFileSync(new URL(icon.src, LOGO));
    const src = hashed(icon.src, bytes);
    files.writeFileSync(`${assets}/${src}`, bytes);
    return { ...icon, src };
  });
  const bytes = new TextEncoder().encode(`${JSON.stringify({ ...manifest, icons })}\n`);
  const name = hashed(`ceyx${MANIFEST_SUFFIX}`, bytes);
  files.rmSync(`${assets}/${built}`);
  files.writeFileSync(`${assets}/${name}`, bytes);
  for (const document of NAMING) {
    const path = `${folder}/${document}`;
    if (files.existsSync(path)) {
      const text = new TextDecoder().decode(files.readFileSync(path));
      files.writeFileSync(path, text.replaceAll(built, name));
    }
  }
}
