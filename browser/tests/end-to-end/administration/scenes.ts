/**
 * The invented libraries the screens of 0.3.0 are drawn over on the test page (TST-1.5): each
 * scene names the screen drawn and the library it reads, so that a test opens one by its name.
 */
import {
  healthOf,
  person,
  personId,
  personalFolder,
  sequence,
  server,
  session,
} from "../../administration/administration";
import { Library, PERSON, entry, folder, type Sent } from "../../administration/library";

/** The scenes of the test page. */
export const SCENES = [
  "home",
  "home-empty",
  "search",
  "search-empty",
  "folders",
  "folders-top",
  "folders-empty",
  "folders-failed",
  "place",
  "trash",
  "trash-empty",
  "admin-folders",
  "admin-library",
  "admin-people",
  "admin-people-loading",
  "admin-people-empty",
  "admin-people-failed",
  "admin-activity",
  "admin-activity-person",
  "admin-activity-loading",
  "admin-activity-empty",
  "admin-activity-failed",
  "admin-health",
  "admin-health-trouble",
  "admin-health-loading",
  "admin-health-failed",
  "activity",
] as const;

/** The scenes too long for an image, for what is measured in them. */
export const LONG_SCENES = ["admin-folders-long"] as const;

/** A scene of the test page. */
export type Scene = (typeof SCENES)[number] | (typeof LONG_SCENES)[number];

/** The address of each scene. */
export const ADDRESSES: Readonly<Record<Scene, string>> = {
  home: "/",
  "home-empty": "/",
  search: "/?search=store",
  "search-empty": "/?search=nothing",
  folders: "/folders/f_sales",
  "folders-top": "/folders",
  "folders-empty": "/folders/f_south",
  "folders-failed": "/folders/f_sales",
  place: "/folders/f_sales?item=d_margin",
  trash: "/trash",
  "trash-empty": "/trash",
  "admin-folders": "/admin/folders",
  "admin-folders-long": "/admin/folders",
  "admin-library": "/admin/library",
  "admin-people": "/admin/people",
  "admin-people-loading": "/admin/people",
  "admin-people-empty": "/admin/people",
  "admin-people-failed": "/admin/people",
  "admin-activity": "/admin/activity",
  "admin-activity-person": "/admin/people",
  "admin-activity-loading": "/admin/activity",
  "admin-activity-empty": "/admin/activity",
  "admin-activity-failed": "/admin/activity",
  "admin-health": "/admin/health",
  "admin-health-trouble": "/admin/health",
  "admin-health-loading": "/admin/health",
  "admin-health-failed": "/admin/health",
  activity: "/activity",
};

/** Whether `name` names a scene. */
export function isScene(name: string): name is Scene {
  return [...SCENES, ...LONG_SCENES].some((scene) => scene === name);
}

/** Every may of an author who may organize and share. */
const AUTHOR = ["view", "favorites", "folders", "create", "organize", "delete", "grant", "endorse"];

/** When an item went to the trash bin, and when it is removed for good. */
function trashed(from: string | undefined, withFolder?: string): Sent {
  return {
    trash: {
      since: "2026-12-10T09:00:00Z",
      until: "2027-01-09T09:00:00Z",
      ...(from === undefined ? {} : { from }),
      ...(withFolder === undefined ? {} : { with: withFolder }),
    },
  };
}

/** The folders of the invented company. */
function folders(): Sent[] {
  return [
    folder("p_own", "Mariana Rojas", AUTHOR),
    folder("f_company", "Andina Retail", AUTHOR, { grants: [], effective: [] }),
    folder("f_sales", "Sales", AUTHOR, {
      parent: "f_company",
      grants: [{ group: "sales", level: "edit" }],
      effective: [
        { group: "sales", level: "edit", from: "f_sales" },
        { group: "everyone", level: "view", from: "f_company" },
      ],
    }),
    folder("f_north", "North region", AUTHOR, {
      parent: "f_sales",
      grants: [{ group: "north", level: "manage" }],
      effective: [
        { group: "north", level: "manage", from: "f_north" },
        { group: "sales", level: "edit", from: "f_sales" },
        { group: "everyone", level: "view", from: "f_company" },
      ],
    }),
    folder("f_south", "South region", AUTHOR, { parent: "f_sales" }),
    folder("f_finance", "Finance", ["view", "favorites"], { parent: "f_company" }),
    folder("f_old", "Old reports", AUTHOR, { parent: "f_sales", ...trashed("f_sales") }),
  ];
}

/** The entries of the invented company. */
function entries(): Sent[] {
  return [
    entry("d_budget", "Budget review", "f_sales", AUTHOR, {
      description: "The budget of the year.",
      tags: ["budget", "2026"],
      endorsed: { by: PERSON, at: "2026-12-01T09:00:00Z" },
    }),
    entry("d_margin", "Margin by store", "f_sales", AUTHOR),
    entry("d_pattern", "Weekly report", "f_sales", AUTHOR, { kind: "pattern" }),
    entry("d_cash", "Cash position", "f_finance", ["view", "favorites"]),
    entry("d_plan", "Store plan", "p_own", AUTHOR),
    entry("d_q1", "First quarter", "f_old", AUTHOR, trashed("f_old", "f_old")),
    entry("d_q2", "Second quarter", "f_old", AUTHOR, trashed("f_old", "f_old")),
    entry("d_alone", "Draft of the plan", "f_sales", AUTHOR, trashed("f_sales")),
  ];
}

/** The records of the person's own activity. */
function records(): Sent[] {
  const acts: [string, string, Sent][] = [
    ["2026-12-18T08:40:00Z", "rename", { kind: "dashboard", id: "d_budget" }],
    ["2026-12-18T08:31:00Z", "set_tags", { kind: "dashboard", id: "d_budget" }],
    ["2026-12-18T08:12:00Z", "create_folder", { kind: "folder", id: "f_south" }],
    ["2026-12-18T08:00:00Z", "sign_in", {}],
  ];
  return acts.map(([at, act, object], index) => ({
    contract: "ceyx.activity_record",
    contract_version: "1.0.0",
    record_id: `0194c3d2-1a2b-7c3d-8e4f-00000000000${String(index)}`,
    at,
    actor: { kind: "person", person: PERSON },
    door: "browser",
    act,
    ...(object["kind"] === undefined ? {} : { object }),
    outcome: "done",
    previous: `sha256:${"c1".repeat(32)}`,
    request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e02",
  }));
}

/** The people of the invented company, and one who left no name. */
function people(): Sent[] {
  return [
    person("ana", "a1", {
      name: "Ana Ruiz",
      email: "ana@example.invalid",
      role: "administrator",
      groups: ["administrators", "finance", "north", "sales"],
      sessions_alive: 3,
      last_sign_in: "2026-12-18",
      personal_folder: { folder: "p_ana", last_used: "2026-06-03" },
    }),
    person("luis", "b2", {
      name: "Luis Peña",
      email: "luis@example.invalid",
      role: "author",
      groups: ["sales"],
      sessions_alive: 1,
    }),
    person("person-1", "c3", {
      name: "Mariana Rojas",
      email: "mariana@example.invalid",
      last_sign_in: "2026-11-02",
    }),
    person("third", "d5", { email: "third@example.invalid", role: "reader", sessions_alive: 1 }),
  ];
}

/** What everyone did, newest first: a person, a former member, an operator and the server. */
function everyonesRecords(): Sent[] {
  const by = (subject: string) => ({ kind: "person", person: personId(subject) });
  const acts: [string, Sent, Sent][] = [
    ["set_grants", by("ana"), { object: { kind: "folder", id: "f_north" } }],
    [
      "rename",
      by("luis"),
      {
        object: { kind: "dashboard", id: "d_budget" },
        outcome: "refused",
        error: "CYX_LIB_NOT_ALLOWED",
      },
    ],
    ["sign_out", by("former"), {}],
    ["delete", { kind: "operator", command: "storage check" }, { door: "command" }],
    [
      "chain_opened",
      { kind: "system", server: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e03" },
      { door: "server", object: { kind: "log", id: "activity/2026-12-18" } },
    ],
  ];
  return acts.map(([act, actor, more], index) => ({
    contract: "ceyx.activity_record",
    contract_version: "1.0.0",
    record_id: `0194c3d2-1a2b-7c3d-8e4f-10000000000${String(index)}`,
    at: `2026-12-18T09:0${String(5 - index)}:00Z`,
    actor,
    door: "browser",
    act,
    outcome: "done",
    ...(act === "chain_opened" ? {} : { previous: `sha256:${"c1".repeat(32)}` }),
    request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e02",
    ...more,
  }));
}

/** Health with trouble: storage unreachable, two configurations and two damaged objects. */
function trouble(): Sent {
  return healthOf({
    identity_provider: { state: "unreachable", checked_at: "2026-12-18T09:59:30Z" },
    storage: {
      state: "unreachable",
      last_proof_at: "2026-12-18T09:00:00Z",
      clock_offset_seconds: 4,
    },
    servers: [server("ceyx-a", "d4"), server("ceyx-b", "e5"), server("ceyx-c", "d4")],
    configurations_differ: true,
    damage: ["entries/d_budget", "folders/f_sales"].map((name) => ({
      found_at: "2026-12-18T03:10:00Z",
      sequence: name,
      finding: "CYX_STO_CORRUPT",
    })),
    damaged: 2,
    limits: { requests_per_minute: 600, servers_alive: 3 },
  });
}

/** Gives `library` what the areas of Administration read in `scene`. */
function administer(library: Library, scene: Scene): void {
  const { installation } = library;
  if (!scene.endsWith("-empty")) {
    installation.people = people();
    installation.personalFolders = [
      personalFolder("p_ana", "ana", "a1", {
        name: "Ana Ruiz",
        last_used: "2026-06-03",
        unused: true,
      }),
      personalFolder("p_own", "person-1", "c3", { name: "Mariana Rojas" }),
    ];
  }
  installation.sessions.set(sequence("a1"), [
    session("computer", "11", true),
    session("phone", "22"),
    session("tablet", "33"),
  ]);
  if (scene === "admin-health-trouble") {
    installation.health = trouble();
  }
  if (scene.startsWith("admin-activity")) {
    library.records = scene === "admin-activity-empty" ? [] : everyonesRecords();
  }
  const reads = ["/admin/people", "/admin/personal_folders", "/admin/health", "/activity"];
  if (scene.startsWith("admin-") && scene.endsWith("-loading")) {
    reads.forEach((path) => library.held.add(path));
  }
  if (scene.startsWith("admin-") && scene.endsWith("-failed")) {
    library.refuse(
      (request) => reads.includes(request.path),
      () => "network",
    );
  }
}

/** How many folders the long scene has. */
export const LONG_FOLDERS = 2000;

/** The folders of the long scene, numbered from 1 in the order of the list. */
function longFolders(): Sent[] {
  return Array.from({ length: LONG_FOLDERS }, (_, index) => {
    const number = String(index + 1).padStart(4, "0");
    return folder(`f_${number}`, `Folder ${number}`, AUTHOR, { grants: [], effective: [] });
  });
}

/** The library of `scene`. */
export function libraryOf(scene: Scene): Library {
  const library = new Library(folders(), entries());
  library.records = records();
  library.preview = {
    contract: "ceyx.access_preview",
    contract_version: "1.0.0",
    act: "set_grants",
    changes: [
      { group: "finance", folder: "f_sales", after: "view" },
      { group: "sales", folder: "f_sales", before: "edit", after: "manage" },
    ],
  };
  administer(library, scene);
  if (scene === "admin-folders") {
    library.folders.push(
      folder("p_ana", "Ana Ruiz", ["view"], { owner: personId("ana") }),
      folder("p_luis", "Luis Peña", ["view"], { owner: personId("luis") }),
    );
  }
  if (scene === "admin-folders-long") {
    library.folders = longFolders();
  }
  if (scene === "folders-empty" || scene === "trash-empty") {
    library.entries = library.entries.filter(
      (each) => each["folder"] !== "f_south" && each["trash"] === undefined,
    );
    library.folders = library.folders.filter((each) => each["trash"] === undefined);
  }
  if (scene === "folders-failed") {
    library.refuse(
      (request) => request.path === "/folders",
      () => "network",
    );
  }
  return library;
}

/** The favorites of `scene`. */
export function favoritesOf(scene: Scene): readonly string[] {
  return scene === "home-empty" ? [] : ["d_budget", "f_sales", "d_cash", "p_own", "d_margin"];
}

/** The pinned items of every scene. */
export const PINNED = ["d_budget", "f_north"] as const;
