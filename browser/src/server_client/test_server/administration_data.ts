/**
 * The invented data of the test implementation for the calls of Administration of 0.3.0
 * (CIN-3.6, TST-1.5): one person, one personal folder, what Health shows and a verification of
 * the log. Nothing here comes from a real installation.
 */

/** A document as the server sends it, before it is read. */
type SentDocument = Readonly<Record<string, unknown>>;

/** The invented identity of the person Administration lists. */
const LISTED_PERSON = {
  issuer: "https://identity.preview.invalid/realm",
  subject: "preview-person-0002",
};

/** The invented name of that person's sequence. */
const LISTED_SEQUENCE = "0f".repeat(32);

/** The invented people of Administration (CON-67.3). */
export const PEOPLE: readonly SentDocument[] = [
  {
    contract: "ceyx.admin_person",
    contract_version: "1.0.0",
    person: LISTED_SEQUENCE,
    id: LISTED_PERSON,
    name: "Preview colleague",
    last_sign_in: "2026-12-01",
    role: "author",
    groups: ["preview-authors"],
    sessions_alive: 1,
    personal_folder: { folder: "f_preview_colleague", last_used: "2026-08-01" },
  },
];

/** The invented personal folders of Administration (CON-67.4). */
export const PERSONAL_FOLDERS: readonly SentDocument[] = [
  {
    contract: "ceyx.admin_personal_folder",
    contract_version: "1.0.0",
    folder: "f_preview_colleague",
    owner: { person: LISTED_SEQUENCE, id: LISTED_PERSON, name: "Preview colleague" },
    last_used: "2026-08-01",
    unused: true,
  },
];

/** What the invented Health shows (CON-67.5). */
export const HEALTH: SentDocument = {
  contract: "ceyx.health",
  contract_version: "1.0.0",
  identity_provider: { state: "reachable", checked_at: "2026-12-01T08:00:00Z" },
  storage: { state: "writable", last_proof_at: "2026-12-01T08:00:00Z", clock_offset_seconds: 0 },
  read_only: false,
  servers: [
    {
      name: "preview-server",
      version: "0.3.0",
      configuration: "d4".repeat(32),
      last_sign_of_life: "2026-12-01T08:00:00Z",
    },
  ],
  configurations_differ: false,
  feeds_lag_seconds: 2,
  index: { entries: 2, memory_bytes: 4096 },
  damage: [],
  limits: { requests_per_minute: 600, servers_alive: 1 },
};

/** The invented verification of the log: whole (CON-67.6). */
export const VERIFICATION: SentDocument = {
  contract: "ceyx.activity_verification",
  contract_version: "1.0.0",
  outcome: "whole",
  days: 7,
};
