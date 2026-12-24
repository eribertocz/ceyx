/**
 * The data the browser is measured with (PRF-8.5, UXQ-5.3): 100 000 items in 10 000 folders, as
 * STO-12.21 has them, one folder with 10 000 of them, 10 000 people and 10 000 records of the
 * activity log. Everything is invented (TST-1.5) and the same on every run (PRF-8.1): it is drawn
 * from its place in the list, never from chance. The server of the measurement holds it, never
 * the page.
 */
import { person, personalFolder } from "../administration/administration";
import { Library, PERSON, entry, folder, type Sent } from "../administration/library";

/** How much there is of each thing. */
export interface Amounts {
  /** The folders. */
  readonly folders: number;
  /** The entries, those of the long list included. */
  readonly entries: number;
  /** The items of each long list: the entries of one folder, the people and the records. */
  readonly listed: number;
}

/** The amounts measured. */
export const MEASURED: Amounts = { folders: 10_000, entries: 100_000, listed: 10_000 };

/** The folders under each folder above the last level (STO-12.21). */
const BRANCHES = 10;

/** The folder of the long list, at the top. */
export const LONG_FOLDER = "f_000000";

/** Every action of someone who may do all in a folder. */
const MAY = ["view", "favorites", "folders", "create", "organize", "delete", "grant", "endorse"];

/** The words of the names, invented. */
const WORDS = [
  "bace",
  "difo",
  "guha",
  "jeki",
  "lomu",
  "nape",
  "quiro",
  "suta",
  "vewi",
  "xozu",
  "brancle",
  "drinfro",
  "glupla",
  "prestri",
  "vorksta",
] as const;

/** The word at `place`, over and over. */
function word(place: number): string {
  return WORDS[place % WORDS.length] ?? "";
}

/** A name of about 40 characters (STO-12.20), one for each `number`. */
function nameOf(number: number): string {
  const count = WORDS.length;
  const words = [number, number / count, number / count ** 2, number / 7, number / 11];
  return `${words.map((place) => word(Math.floor(place))).join(" ")} ${String(number)}`;
}

/** `number` in 6 digits. */
function digits(number: number): string {
  return String(number).padStart(6, "0");
}

/** The digits of a sequence of the person `number`: a pair repeated is not enough for 10 000. */
function sequenceOf(number: number): string {
  return number.toString(16).padStart(64, "0");
}

/** The folders, breadth first, ten under each. */
function foldersOf(amounts: Amounts): Sent[] {
  return Array.from({ length: amounts.folders }, (_, number) => {
    const parent = number < BRANCHES ? undefined : Math.floor(number / BRANCHES) - 1;
    return folder(`f_${digits(number)}`, `Folder ${nameOf(number)}`, MAY, {
      grants: [],
      effective: [],
      ...(parent === undefined ? {} : { parent: `f_${digits(parent)}` }),
    });
  });
}

/**
 * The entries: those of the long list in the first folder, which with its ten folders make it,
 * and the others spread over the other folders.
 */
function entriesOf(amounts: Amounts): Sent[] {
  const inLong = amounts.listed - BRANCHES;
  return Array.from({ length: amounts.entries }, (_, number) => {
    const holder = number < inLong ? 0 : 1 + (number % (amounts.folders - 1));
    const tags = [word(number), word(number + 3)];
    const trash = { since: "2026-12-10T09:00:00Z", until: "2027-01-09T09:00:00Z" };
    const more = {
      description: `${nameOf(number + 1)} ${nameOf(number + 2)}`,
      tags,
      // One entry in a hundred of the others is in the trash bin.
      ...(number >= inLong && number % 100 === 0
        ? { trash: { ...trash, from: `f_${digits(holder)}` } }
        : {}),
    };
    return entry(`d_${digits(number)}`, `Item ${nameOf(number)}`, `f_${digits(holder)}`, MAY, more);
  });
}

/** The people, and the personal folder of each. */
function administer(library: Library, amounts: Amounts): void {
  const numbers = Array.from({ length: amounts.listed }, (_, number) => number);
  library.installation.people = numbers.map((number) =>
    person(`person-${String(number)}`, "00", {
      person: sequenceOf(number),
      name: `Person ${nameOf(number)}`,
      email: `person-${String(number)}@example.invalid`,
      role: number % 10 === 0 ? "author" : "reader",
      groups: ["sales", "finance"],
      sessions_alive: number % 3,
    }),
  );
  library.installation.personalFolders = numbers.map((number) =>
    personalFolder(`p_${digits(number)}`, `person-${String(number)}`, "00", {
      name: `Person ${nameOf(number)}`,
    }),
  );
}

/** The records of the activity log, newest first. */
function recordsOf(amounts: Amounts): Sent[] {
  const last = Date.UTC(2026, 11, 18, 9);
  return Array.from({ length: amounts.listed }, (_, number) => ({
    contract: "ceyx.activity_record",
    contract_version: "1.0.0",
    record_id: `0194c3d2-1a2b-7c3d-8e4f-${number.toString(16).padStart(12, "0")}`,
    at: new Date(last - number * 60_000).toISOString(),
    actor: { kind: "person", person: PERSON },
    door: "browser",
    act: number % 2 === 0 ? "rename" : "set_tags",
    object: { kind: "dashboard", id: `d_${digits(number)}` },
    outcome: "done",
    previous: `sha256:${"c1".repeat(32)}`,
    request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e02",
  }));
}

/** The library of `amounts`. */
export function largeLibrary(amounts: Amounts): Library {
  const library = new Library(foldersOf(amounts), entriesOf(amounts));
  library.records = recordsOf(amounts);
  administer(library, amounts);
  return library;
}
