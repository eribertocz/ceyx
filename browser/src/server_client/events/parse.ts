/**
 * The reading of an event stream in the format of Server-Sent Events (CON-33.1, PRI-23): its
 * lines, cut anywhere across chunks, become messages with `id`, `event` and `data`; the comment
 * `: closing` of a server that stops (CON-33.4) is seen. Other comments only keep the stream
 * alive (CON-33.3).
 */

/** One message of the stream: the cursor `id`, the type `event` and the text `data`. */
export interface StreamMessage {
  /** The last `id` the stream gave, this message's or an earlier one's (CON-14.2). */
  readonly id: string;
  /** The type of the message; `message` when the stream gave none. */
  readonly event: string;
  /** The data, its lines joined by line feeds. */
  readonly data: string;
}

/** What a chunk of the stream gives: a message, or the comment of a server that stops. */
export type StreamItem =
  { readonly kind: "message"; readonly message: StreamMessage } | { readonly kind: "closing" };

/** The comment line of a server that is stopping (CON-33.4). */
const CLOSING_COMMENT = ": closing";

/** The type of a message that names none. */
const DEFAULT_EVENT = "message";

/** The byte order mark a stream may start with. */
const BYTE_ORDER_MARK = "\uFEFF";

/** The parser of one connection of a stream. */
export class EventStreamParser {
  #lastEventId: string;
  #idBuffer: string;
  #pending = "";
  #afterCarriageReturn = false;
  #started = false;
  #event = "";
  #data: string[] = [];

  /** A parser whose last `id` is `lastEventId`, the one of the previous connection. */
  constructor(lastEventId: string) {
    this.#lastEventId = lastEventId;
    this.#idBuffer = lastEventId;
  }

  /**
   * The last `id` of a message the stream ended (CON-33.2); an `id` takes effect only at the
   * blank line that ends its message, so that a cut message is asked again.
   */
  get lastEventId(): string {
    return this.#lastEventId;
  }

  /** The items of `text`, the next decoded chunk of the stream. */
  push(text: string): StreamItem[] {
    let chunk = text;
    if (!this.#started && chunk.length > 0) {
      this.#started = true;
      chunk = chunk.startsWith(BYTE_ORDER_MARK) ? chunk.slice(1) : chunk;
    }
    if (this.#afterCarriageReturn && chunk.startsWith("\n")) {
      chunk = chunk.slice(1);
    }
    this.#afterCarriageReturn = chunk.endsWith("\r");
    const lines = (this.#pending + chunk).split(/\r\n|\r|\n/);
    this.#pending = lines.pop() ?? "";
    return lines.flatMap((line) => this.#line(line));
  }

  /** The items of one whole line. */
  #line(line: string): StreamItem[] {
    if (line === "") {
      return this.#dispatch();
    }
    if (line.startsWith(":")) {
      return line === CLOSING_COMMENT ? [{ kind: "closing" }] : [];
    }
    const colon = line.indexOf(":");
    const name = colon < 0 ? line : line.slice(0, colon);
    const rest = colon < 0 ? "" : line.slice(colon + 1);
    this.#field(name, rest.startsWith(" ") ? rest.slice(1) : rest);
    return [];
  }

  /** Keeps the field `name` of `value`; an unknown field is ignored. */
  #field(name: string, value: string): void {
    if (name === "event") {
      this.#event = value;
    } else if (name === "data") {
      this.#data.push(value);
    } else if (name === "id" && !value.includes("\u0000")) {
      this.#idBuffer = value;
    }
  }

  /** The message the blank line ends, if it has data. */
  #dispatch(): StreamItem[] {
    this.#lastEventId = this.#idBuffer;
    const event = this.#event === "" ? DEFAULT_EVENT : this.#event;
    const data = this.#data;
    this.#event = "";
    this.#data = [];
    if (data.length === 0) {
      return [];
    }
    return [{ kind: "message", message: { id: this.#lastEventId, event, data: data.join("\n") } }];
  }
}
