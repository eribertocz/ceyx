/**
 * Receipt (8.6, number 10): shows and downloads receipts.
 *
 * It gives the form of what a figure says of its receipts (RCT-1.3) and the ports by which they are
 * shown and downloaded. A receipt is passed on as Accipiter signed it, never read or changed here
 * (RCT-1.2).
 */

import type { VerifiedTail } from "../contracts/index";

/** What an answer says of its receipts, the same for one in JSON and one that was a stream. */
export type AnswerReceipts = Pick<
  VerifiedTail,
  "confidence" | "data_as_of" | "notices" | "receipts"
>;

/** One receipt of an answer. */
export type AnswerReceipt = AnswerReceipts["receipts"][number];

/** Why a receipt was not downloaded. */
export type DownloadFault =
  /** The browser refused to save the file. */
  "not_saved";

/** Where a receipt goes. */
export interface ReceiptPorts {
  /** Saves `receipt`, byte for byte as Accipiter signed it: `undefined`, or why it was not. */
  download(receipt: AnswerReceipt): DownloadFault | undefined;
}

/** Shows the receipts of a figure. */
export interface ReceiptView {
  /** Shows `receipts`, those of the figure at `anchor`, which takes the focus back when it closes. */
  show(receipts: AnswerReceipts, anchor: HTMLElement): void;
}
