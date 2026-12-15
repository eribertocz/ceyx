/**
 * The invented data of the test implementation of the server client (CIN-3.6, TST-1.5): one
 * document for each read of 0.2.0, as the server sends it; the tests of the test implementation
 * read each one with the call of its route, which accepts only what its schema accepts. Nothing
 * here comes from a real installation.
 */

/** A document as the server sends it, before it is read. */
type SentDocument = Readonly<Record<string, unknown>>;

/** The invented installation values (CON-43.1): no brand, English. */
export const INSTALLATION: SentDocument = {
  contract: "ceyx.installation",
  contract_version: "1.0.0",
  development: false,
  language: "en",
  locale: "en-GB",
};

/** The invented person, signed in for the first time (CON-19.8). */
export const PERSON: SentDocument = {
  contract: "ceyx.person",
  contract_version: "1.0.0",
  id: { issuer: "https://identity.preview.invalid/realm", subject: "preview-person-0001" },
  last_sign_in: "2026-12-01",
  preferences: {},
};

/** The invented capabilities of an author of 0.2.0 (CON-12.1). */
export const CAPABILITIES: SentDocument = {
  contract: "ceyx.capabilities",
  contract_version: "1.0.0",
  ceyx_version: "0.2.0",
  keep_until: "2026-12-01T10:00:00Z",
  contracts: [
    { contract: "ceyx.capabilities", major: 1 },
    { contract: "ceyx.error", major: 1 },
    { contract: "ceyx.event", major: 1 },
    { contract: "ceyx.installation", major: 1 },
    { contract: "ceyx.person", major: 1 },
    { contract: "ceyx.sessions", major: 1 },
  ],
  accipiter: { version: "0.8.0", contract_versions: {}, functions: [] },
  role: "author",
  may: ["own_activity"],
  panel_types: [],
  size_classes: [],
  operators: [],
  design_defaults: { sets: [] },
  palettes: [],
  themes: ["light", "dark", "high-contrast-light", "high-contrast-dark"],
  typefaces: [],
  unicode_version: "16.0.0",
  export_formats: [],
  link_hosts: [],
  limits: { contracts: {}, use: {}, accipiter: {} },
  languages: {
    interface: ["en", "es"],
    locales: ["en-GB", "en-US", "es-ES"],
    language: "en",
    locale: "en-GB",
  },
  commands: [],
};

/** The invented sessions: the current one, on a computer (CON-44.1). */
export const SESSIONS: SentDocument = {
  contract: "ceyx.sessions",
  contract_version: "1.0.0",
  sessions: [
    {
      handle: "5a".repeat(32),
      kind: "person",
      device: "computer",
      started: "2026-12-01T08:00:00Z",
      last_used: "2026-12-01T09:00:00Z",
      current: true,
    },
  ],
};
