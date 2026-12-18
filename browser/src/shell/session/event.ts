/**
 * The reading of a message of the event stream as `ceyx.event` (CON-14): its data read strictly,
 * as an answer of the server is read, within the 2 KiB of one event (CON-14.10). A message that
 * is not a `ceyx.event` is ignored.
 */
import type { StreamMessage } from "../../server_client";
import { readAnswer, type Expected } from "../../server_client/calls/answer";
import type { EventDocument } from "../../server_client/calls/index";

/** What the data of a message of the event stream is: one `ceyx.event` of at most 2 KiB. */
export const EVENT: Expected<EventDocument> = {
  contract: "ceyx.event",
  bytes: 2048,
  pick: (typed) => (typed.contract === "ceyx.event" ? typed.value : undefined),
};

/** The `ceyx.event` of `message`, or `undefined` when its data is not one. */
export async function eventOf(message: StreamMessage): Promise<EventDocument | undefined> {
  const read = await readAnswer(new Response(message.data), EVENT);
  return read?.value;
}
