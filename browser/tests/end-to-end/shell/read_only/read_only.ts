// What the tests of the read-only line share: the application of the test page on a server that is
// read-only or not, and two servers of the event stream, each its own process of the network, whose
// mode a test changes (REL-6.4).
import type { Page } from "@playwright/test";
import { createServer, type Server, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import { fileURLToPath } from "node:url";

import { modeEvent } from "../../../shell/screens/delivery";
import { expect } from "../../base_components/gallery";

export { expect, test } from "../../base_components/gallery";

/** The address of the application over the network of the browser, on the server of the test page. */
const APPLICATION = `/@fs${fileURLToPath(new URL("application.html", import.meta.url))}`;

/** What the browser asks for before it reads the stream of another origin, as this one is. */
const OTHER_ORIGIN = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "*",
};

/** The line of a server that is read-only. */
export function lineOf(page: Page) {
  return page.locator("[data-component='read-only']");
}

/** What the application of the test page is opened with. */
export interface Opened {
  /** The address of the screen. */
  readonly at?: string;
  /** Whether the notice of development is there too. */
  readonly development?: boolean;
}

/** Opens the application on a server that is read-only, `width` CSS px wide, once the line shows. */
export async function openReadOnly(page: Page, width: number, opened: Opened = {}): Promise<void> {
  const parameters = new URLSearchParams({
    fixture: "application",
    at: opened.at ?? "/",
    read_only: "1",
    ...(opened.development === true ? { development: "1" } : {}),
  });
  await page.setViewportSize({ width, height: 900 });
  await page.goto(`/?${parameters.toString()}`);
  await expect(lineOf(page)).toBeVisible();
}

/** A server of Ceyx, as far as its event streams go: each starts with its mode (REL-6.4). */
export class StreamServer {
  readonly #streams = new Set<ServerResponse>();
  readonly #server: Server;
  #isReadOnly = false;

  /** A server that writes. */
  constructor() {
    this.#server = createServer((request, answer) => {
      if (request.method === "OPTIONS") {
        answer.writeHead(204, OTHER_ORIGIN).end();
        return;
      }
      answer.writeHead(200, {
        "Content-Type": "text/event-stream",
        "Cache-Control": "no-store",
        ...OTHER_ORIGIN,
      });
      answer.write(modeEvent(this.#isReadOnly));
      this.#streams.add(answer);
      answer.on("close", () => this.#streams.delete(answer));
    });
  }

  /** Listens, and gives the address of its event stream (CON-33.1). */
  async listen(): Promise<string> {
    if (!this.#server.listening) {
      await new Promise<void>((resolve) => {
        this.#server.listen(0, "127.0.0.1", resolve);
      });
    }
    const { port } = this.#server.address() as AddressInfo;
    return `http://127.0.0.1:${String(port)}/api/v1/events`;
  }

  /** How many streams it holds. */
  get held(): number {
    return this.#streams.size;
  }

  /** Becomes read-only, or writes again, and says so on every stream it holds. */
  become(isReadOnly: boolean): void {
    this.#isReadOnly = isReadOnly;
    for (const stream of this.#streams) {
      stream.write(modeEvent(isReadOnly));
    }
  }

  /** Stops, and ends every stream. */
  stop(): void {
    this.#server.close();
    this.#server.closeAllConnections();
  }
}

/**
 * Opens the application at the screen `at`, with the event stream of `server`. The page asks the
 * server itself: a request that Playwright redirects gives no stream in WebKit.
 */
export async function openOn(page: Page, server: StreamServer, at: string): Promise<void> {
  const parameters = new URLSearchParams({ at, events: await server.listen() });
  const before = server.held;
  await page.goto(`${APPLICATION}?${parameters.toString()}`);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await expect.poll(() => server.held).toBe(before + 1);
}
