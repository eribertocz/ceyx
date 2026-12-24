/**
 * What an installation of 0.4.0 answers besides its library (TST-1.5): several identity providers
 * (REL-5.8), and the first event of every stream, which says the mode of its server (REL-6.4).
 */
import type { Sent } from "../../administration/library";

/** The names of the invented identity providers, the first that of the installation. */
const NAMES = [
  "Andina Retail",
  "Patagonia Logistics",
  "Norte Foods",
  "Pacific Partners",
  "Altiplano Textiles",
  "Costa Marketing",
  "Selva Research",
  "The franchises of the southern region and their accountants",
];

/** The members of `ceyx.installation` for `count` identity providers, 8 at most: none for one. */
export function issuersOf(count: number): Sent {
  return count < 2
    ? {}
    : {
        issuers: NAMES.slice(0, count).map((name, index) => ({
          id: `company_${String(index + 1)}`,
          name,
        })),
      };
}

/** The message `read_only_changed` of a server that is read-only, or that writes. */
export function modeEvent(isReadOnly: boolean): string {
  const document = {
    contract: "ceyx.event",
    contract_version: "1.0.0",
    id: "s0000000000000001",
    event: "read_only_changed",
    at: "2026-12-18T10:00:00Z",
    read_only: isReadOnly,
  };
  return `id: ${document.id}\nevent: ${document.event}\ndata: ${JSON.stringify(document)}\n\n`;
}
