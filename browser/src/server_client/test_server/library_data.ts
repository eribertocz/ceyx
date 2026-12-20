/**
 * The invented data of the test implementation for the calls of 0.3.0 (CIN-3.6, TST-1.5): the
 * folders, the entries and the records of the activity log the preview lists, an access preview
 * for an act tried, and the error of an item that is not found. Nothing here comes from a real
 * installation.
 */

/** A document as the server sends it, before it is read. */
type SentDocument = Readonly<Record<string, unknown>>;

/** The invented person, as the documents name them. */
const PREVIEW_PERSON = {
  issuer: "https://identity.preview.invalid/realm",
  subject: "preview-person-0001",
};

/** The invented folders: the person's own personal folder, then two shared folders. */
export const FOLDERS: readonly SentDocument[] = [
  {
    contract: "ceyx.folder",
    contract_version: "1.0.0",
    id: "f_preview_own",
    name: "Preview person",
    kind: "personal",
    owner: PREVIEW_PERSON,
    may: ["view", "create", "edit", "organize", "delete", "favorites", "personal_folder"],
    identity: `sha256:${"a1".repeat(32)}`,
  },
  {
    contract: "ceyx.folder",
    contract_version: "1.0.0",
    id: "f_preview_company",
    name: "Company",
    kind: "shared",
    may: ["view", "favorites"],
    identity: `sha256:${"a2".repeat(32)}`,
  },
  {
    contract: "ceyx.folder",
    contract_version: "1.0.0",
    id: "f_preview_finance",
    name: "Finance",
    parent: "f_preview_company",
    kind: "shared",
    may: ["view", "create", "edit", "organize", "favorites"],
    identity: `sha256:${"a3".repeat(32)}`,
  },
];

/** The invented entries: two dashboards of the folder Finance. */
export const ENTRIES: readonly SentDocument[] = [
  {
    contract: "ceyx.entry",
    contract_version: "1.0.0",
    id: "d_preview_budget",
    kind: "dashboard",
    name: "Budget review",
    tags: ["budget"],
    folder: "f_preview_finance",
    may: ["view", "favorites", "edit", "organize"],
    created: { at: "2026-11-02T09:00:00Z", by: PREVIEW_PERSON },
    identity: `sha256:${"b1".repeat(32)}`,
  },
  {
    contract: "ceyx.entry",
    contract_version: "1.0.0",
    id: "d_preview_cash",
    kind: "dashboard",
    name: "Cash position",
    folder: "f_preview_finance",
    may: ["view", "favorites"],
    created: { at: "2026-11-03T09:00:00Z", by: PREVIEW_PERSON },
    identity: `sha256:${"b2".repeat(32)}`,
  },
];

/** The invented folder a creation answers: a new folder at the top. */
export const CREATED_FOLDER: SentDocument = {
  contract: "ceyx.folder",
  contract_version: "1.0.0",
  id: "f_preview_new",
  name: "New folder",
  kind: "shared",
  may: ["view", "favorites"],
  identity: `sha256:${"a4".repeat(32)}`,
};

/** The invented draft an import answers, in the person's personal folder (EXP-7.9). */
export const CREATED_ENTRY: SentDocument = {
  contract: "ceyx.entry",
  contract_version: "1.0.0",
  id: "d_preview_imported",
  kind: "dashboard",
  name: "Imported dashboard",
  folder: "f_preview_own",
  may: ["view", "favorites", "edit", "organize", "delete"],
  created: { at: "2026-12-01T09:30:00Z", by: PREVIEW_PERSON },
  identity: `sha256:${"b3".repeat(32)}`,
};

/** The invented records of the person's own activity, newest first. */
export const RECORDS: readonly SentDocument[] = [
  {
    contract: "ceyx.activity_record",
    contract_version: "1.0.0",
    record_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e01",
    at: "2026-12-01T08:00:00Z",
    actor: { kind: "person", person: PREVIEW_PERSON },
    door: "browser",
    act: "sign_in",
    outcome: "done",
    previous: `sha256:${"c1".repeat(32)}`,
    request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e02",
  },
];

/** The invented sessions of another person, as Administration reads them (CON-67.1). */
export const PERSON_SESSIONS: SentDocument = {
  contract: "ceyx.sessions",
  contract_version: "1.0.0",
  sessions: [
    {
      handle: "6b".repeat(32),
      kind: "person",
      device: "phone",
      started: "2026-12-01T07:00:00Z",
      last_used: "2026-12-01T07:30:00Z",
      current: false,
    },
  ],
};

/** The invented answer of an act tried (CON-63): no group gains or loses access. */
export const ACCESS_PREVIEW: SentDocument = {
  contract: "ceyx.access_preview",
  contract_version: "1.0.0",
  act: "move",
  changes: [],
};

/** The invented error of an item that does not exist or may not be viewed (CON-13.4). */
export const NOT_FOUND: SentDocument = {
  contract: "ceyx.error",
  contract_version: "1.0.0",
  code: "CYX_LIB_NOT_FOUND",
  class: "not_found",
  source: "ceyx",
  message: "Not found.",
  request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e03",
};
