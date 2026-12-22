/**
 * The invented libraries the screens of 0.3.0 are drawn over on the test page (TST-1.5): each
 * scene names the screen drawn and the library it reads, so that a test opens one by its name.
 */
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
  "activity",
] as const;

/** A scene of the test page. */
export type Scene = (typeof SCENES)[number];

/** Whether `name` names a scene. */
export function isScene(name: string): name is Scene {
  return SCENES.some((scene) => scene === name);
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
