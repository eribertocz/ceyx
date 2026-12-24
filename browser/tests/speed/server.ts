/// <reference lib="esnext.disposable" />
/// <reference types="node" />
/**
 * What the browser is measured against (PRF-8.5): the application as it is released, built by
 * its own build, and a server of the large library that answers in 0 ms (PRF-1.1). It speaks
 * HTTP/2, which the application asks for (ADM-8.11), on the loopback address alone, with the
 * invented certificate of the measurements. Playwright starts it before the first test and stops
 * it after the last.
 */
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { createSecureServer, type Http2SecureServer, type ServerHttp2Stream } from "node:http2";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

import { CAPABILITIES, INSTALLATION, SESSIONS } from "../../src/server_client/test_server/data";
import { PERSON, type Sent } from "../administration/library";
import { LONG_FOLDER, MEASURED, largeLibrary } from "./data";

/** Where the application is measured. */
export const ADDRESS = "https://localhost:4319";

/** The port of {@link ADDRESS}. */
const PORT = 4319;

/** The folder of the browser application. */
const BROWSER = fileURLToPath(new URL("../..", import.meta.url));

/** The folder of the built application. */
const BUILT = fileURLToPath(new URL("../../../target/browser", import.meta.url));

/** The folder of the invented certificate of the measurements, signed by no known authority. */
const CERTIFICATE = fileURLToPath(
  new URL("../../../crates/ceyx/examples/chaos/installation/invented", import.meta.url),
);

/** The media types of the files of the application. */
const MEDIA_TYPES: Readonly<Record<string, string>> = {
  ".css": "text/css",
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript",
  ".svg": "image/svg+xml",
  ".woff2": "font/woff2",
};

/** The person: an administrator with favorites and pinned items. */
const RECORD: Sent = {
  contract: "ceyx.person",
  contract_version: "1.0.0",
  id: PERSON,
  name: "Mariana Rojas",
  last_sign_in: "2026-12-01",
  preferences: { language: "en" },
  favorites: ["d_000001", "d_000002", "f_000001"],
  pinned: [LONG_FOLDER, "d_000003"],
};

/** The documents answered outside the library, by address. */
const DOCUMENTS: Readonly<Record<string, Sent>> = {
  "/installation": INSTALLATION,
  "/api/v1/me": RECORD,
  "/api/v1/me/sessions": SESSIONS,
  "/api/v1/capabilities": {
    ...CAPABILITIES,
    may: ["view", "favorites", "delete", "folders", "own_activity"],
    administration: ["folders", "library", "people", "activity", "health"],
  },
};

/** The items of a page: the most of one (CON-64.2), so that a long list is read in 50 pages. */
const PAGE = 200;

const library = largeLibrary(MEASURED);

/** The body of the request of `stream`. */
async function bodyOf(stream: ServerHttp2Stream): Promise<Uint8Array> {
  const parts: Buffer[] = [];
  for await (const part of stream) {
    parts.push(part as Buffer);
  }
  return new Uint8Array(Buffer.concat(parts));
}

/** What the installation answers to `method` on `path`. */
async function answerOf(method: string, path: string, body: Uint8Array): Promise<Response> {
  const document = DOCUMENTS[path];
  if (document !== undefined) {
    return new Response(JSON.stringify(document), {
      headers: { "Content-Type": "application/json" },
    });
  }
  const address = new URL(path, ADDRESS);
  if (method === "GET") {
    address.searchParams.set("limit", String(PAGE));
  }
  return library.fetch(`${address.pathname}${address.search}`, {
    method,
    ...(body.length === 0 ? {} : { body: body as BodyInit }),
  });
}

/** Answers with the file of the application at `path`; any other address is a screen. */
function answerFile(stream: ServerHttp2Stream, path: string): void {
  const name = normalize(path).startsWith("/assets/") ? path : "/index.html";
  const file = readFileSync(join(BUILT, name));
  stream.respond({ ":status": 200, "content-type": MEDIA_TYPES[extname(name)] ?? "text/plain" });
  stream.end(file);
}

/** Answers the request of `stream`. */
async function answer(stream: ServerHttp2Stream, method: string, path: string): Promise<void> {
  if (path === "/api/v1/events") {
    // The event stream opens and says nothing (CON-33).
    stream.respond({ ":status": 200, "content-type": "text/event-stream" });
    stream.write(": open\n\n");
    return;
  }
  if (path !== "/installation" && !path.startsWith("/api/")) {
    answerFile(stream, path);
    return;
  }
  const response = await answerOf(method, path, await bodyOf(stream));
  stream.respond({
    ":status": response.status,
    "content-type": response.headers.get("Content-Type") ?? "application/json",
  });
  stream.end(Buffer.from(await response.arrayBuffer()));
}

/** Starts the server of the large library. */
function serve(): Promise<Http2SecureServer> {
  const server = createSecureServer({
    cert: readFileSync(join(CERTIFICATE, "localhost.pem")),
    key: readFileSync(join(CERTIFICATE, "localhost-key.pem")),
  });
  server.on("stream", (stream, headers) => {
    // A page that is left closes its requests: nothing is owed to it.
    stream.on("error", () => undefined);
    answer(stream, headers[":method"] ?? "GET", headers[":path"] ?? "/").catch((error: unknown) => {
      stream.destroy(error instanceof Error ? error : new Error(String(error)));
    });
  });
  return new Promise((resolve) => {
    server.listen(PORT, "127.0.0.1", () => resolve(server));
  });
}

/** Builds the application, serves it, and returns what stops the server. */
export default async function start(): Promise<() => void> {
  execFileSync("npm", ["run", "build"], { cwd: BROWSER, stdio: "ignore" });
  const server = await serve();
  return () => {
    server.close();
  };
}
