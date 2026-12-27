/**
 * The event stream of the application of a test and of the preview: it stays open, and sends what it
 * is told, as the server does (CON-14).
 */

/** The event that says that what the folder `folder` holds changed (CON-14.13), as it is sent. */
export function libraryChanged(folder: string, number = 1): string {
  const id = `f1:${number.toString(16).padStart(16, "0")}`;
  const event = {
    contract: "ceyx.event",
    contract_version: "1.0.0",
    id,
    event: "library_changed",
    at: "2026-12-18T10:00:00Z",
    about: { folder },
  };
  return `id: ${id}\nevent: library_changed\ndata: ${JSON.stringify(event)}\n\n`;
}

/** The event that says that the stream lost events (CON-14.9), as it is sent. */
export function resync(number = 1): string {
  const id = `f1:${number.toString(16).padStart(16, "0")}`;
  const event = {
    contract: "ceyx.event",
    contract_version: "1.0.0",
    id,
    event: "resync",
    at: "2026-12-18T10:00:00Z",
  };
  return `id: ${id}\nevent: resync\ndata: ${JSON.stringify(event)}\n\n`;
}

/** An event stream that stays open, and starts with `opening`, such as the mode of its server. */
export class EventFeed {
  readonly #open = new Set<ReadableStreamDefaultController<Uint8Array>>();
  readonly #opening: string;
  #sent = 0;

  /** A stream whose readers are first sent `opening`. */
  constructor(opening = "") {
    this.#opening = opening;
  }

  /** An answer that reads the stream, from now on. */
  answer(): Response {
    let held: ReadableStreamDefaultController<Uint8Array> | undefined;
    const body = new ReadableStream<Uint8Array>({
      start: (controller) => {
        held = controller;
        this.#open.add(controller);
        controller.enqueue(new TextEncoder().encode(this.#opening));
      },
      cancel: () => {
        if (held !== undefined) {
          this.#open.delete(held);
        }
      },
    });
    return new Response(body, { status: 200, headers: { "Content-Type": "text/event-stream" } });
  }

  /** Sends `text` as it is. */
  send(text: string): void {
    for (const controller of this.#open) {
      controller.enqueue(new TextEncoder().encode(text));
    }
  }

  /** Says that events were lost, whichever they were (CON-14.9). */
  lost(): void {
    this.#sent += 1;
    this.send(resync(this.#sent));
  }

  /** Says that what the folder `folder` holds changed (CON-14.13). */
  changed(folder: string): void {
    this.#sent += 1;
    this.send(libraryChanged(folder, this.#sent));
  }
}
