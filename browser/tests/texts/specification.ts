/**
 * The values the catalogs must hold, read from the specification: the registry of codes
 * (`spec/reference/error-codes.md`), the table "The texts of the codes" (ERR-5.10), the table
 * "The texts of the screens of 0.2.0" (NAV-1.6), and the tables of texts of the screens of 0.3.0.
 */
import { textOf } from "../contracts/node";

/** One row of a table of the specification: its cells, trimmed. */
type Row = readonly string[];

/** The rows of the first table under the heading `heading` of `text`, its header skipped. */
function tableRows(text: string, heading: string): readonly Row[] {
  const start = text.indexOf(`\n${heading}\n`);
  if (start < 0) {
    throw new Error(`no heading ${heading}`);
  }
  const lines = text.slice(start).split("\n");
  const first = lines.findIndex((line) => line.startsWith("|"));
  const rows: Row[] = [];
  for (const line of lines.slice(first + 2)) {
    if (!line.startsWith("|")) {
      break;
    }
    rows.push(
      line
        .slice(1, -1)
        .split("|")
        .map((cell) => cell.trim()),
    );
  }
  return rows;
}

/** A cell written as code, without its backticks. */
function code(cell: string | undefined): string {
  return (cell ?? "").replaceAll("`", "");
}

/** One code of the registry that has texts (ERR-5.10). */
export interface CodeTexts {
  /** The code. */
  readonly code: string;
  /** The message of the registry: the English title. */
  readonly message: string;
  /** The Spanish title. */
  readonly titleSpanish: string;
  /** What to do, in English. */
  readonly actionEnglish: string;
  /** What to do, in Spanish. */
  readonly actionSpanish: string;
}

/** Every code of the registry that is not a finding of the check, with its texts. */
export async function codeTexts(): Promise<readonly CodeTexts[]> {
  const registry = tableRows(await textOf("spec/reference/error-codes.md"), "# Error codes");
  const errors = await textOf("spec/behavior/errors.md");
  const texts = new Map(
    tableRows(errors, "## The texts of the codes").map((row) => [code(row[0]), row]),
  );
  return registry
    .filter((row) => !(row[1] ?? "").startsWith("finding:"))
    .map((row) => {
      const values = texts.get(code(row[0])) ?? [];
      return {
        code: code(row[0]),
        message: row[3] ?? "",
        titleSpanish: values[1] ?? "",
        actionEnglish: values[2] ?? "",
        actionSpanish: values[3] ?? "",
      };
    });
}

/** One key of the table of the screens of 0.2.0. */
export interface ScreenText {
  /** The key. */
  readonly key: string;
  /** The English value. */
  readonly english: string;
  /** The Spanish value. */
  readonly spanish: string;
}

/** Every key of the table "The texts of the screens of 0.2.0", in its order. */
export async function screenTexts(): Promise<readonly ScreenText[]> {
  return navigationTexts("## The texts of the screens of 0.2.0");
}

/** Every key of the table "The texts of the base components of 0.3.0", in its order. */
export async function componentTexts(): Promise<readonly ScreenText[]> {
  return navigationTexts("## The texts of the base components of 0.3.0");
}

/** One table of texts of the screens of 0.3.0: the file of the specification and its heading. */
export interface TextTable {
  /** The file of the specification, from the root of the repository. */
  readonly file: string;
  /** The heading the table is under. */
  readonly heading: string;
}

/**
 * The tables of texts of the screens from 0.3.0: the addresses, the bars and Home (NAV-16, NAV-17);
 * Folders, the menu of an item, its dialogs and the Trash bin (NAV-18 to NAV-20); Administration
 * and one's own activity (NAV-15); the reload offer (ADM-11.2); the finished
 * screens of 0.4.0 (NAV-21), an identifier for machines (DSG-11.6), and several issuers and a
 * read-only server (REL-6.5); and the logo that says "wait" (IDY-3.4).
 */
export const SCREEN_TABLES: readonly TextTable[] = [
  {
    file: "spec/interface/navigation-library.md",
    heading: "## The texts of the addresses, the bars and Home of 0.3.0",
  },
  {
    file: "spec/interface/navigation-folders.md",
    heading: "## The texts of Folders, the menu of an item, its dialogs and the Trash bin",
  },
  {
    file: "spec/interface/navigation-administration.md",
    heading: "## The texts of Administration and of one's own activity",
  },
  {
    file: "spec/behavior/administration-upgrade.md",
    heading: "## The texts of the reload offer",
  },
  {
    file: "spec/interface/navigation-depth.md",
    heading: "## The texts of the finished screens",
  },
  {
    file: "spec/interface/components.md",
    heading: "## DSG-11 The finish of the components, from 0.4.0",
  },
  {
    file: "spec/behavior/delivery.md",
    heading: "## REL-6 The screens",
  },
  {
    file: "spec/interface/identity.md",
    heading: "## The texts of the wait",
  },
];

/** Every key of `table`, in its order. */
export async function tableTexts(table: TextTable): Promise<readonly ScreenText[]> {
  return textsUnder(table.file, table.heading);
}

/** Every key of the table under `heading` of the texts of the screens, in its order. */
async function navigationTexts(heading: string): Promise<readonly ScreenText[]> {
  return textsUnder("spec/interface/navigation-texts.md", heading);
}

/** Every key of the table under `heading` of `file`, in its order. */
async function textsUnder(file: string, heading: string): Promise<readonly ScreenText[]> {
  const text = await textOf(file);
  return tableRows(text, heading).map((row) => ({
    key: code(row[0]),
    english: row[1] ?? "",
    spanish: row[2] ?? "",
  }));
}
