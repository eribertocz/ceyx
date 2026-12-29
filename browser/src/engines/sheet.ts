/**
 * The sheet of a type (UXQ-3.1): every size class, state, option and hard case it has, each as a panel
 * in a box of its own. The folder of each type has one, `sheet.ts`; the gallery (`browser/gallery/`)
 * draws them all, and no part of the application asks for one, so none is in a release.
 */
import type { VerifiedFigure } from "../chart_format";
import type { Language } from "../texts";
import type { Box } from "./panel/size_class";

/**
 * Makes an invented figure of a sheet from the text of its exact value, `null` for "no value". The
 * gallery gives it: in the application only the module Receipt makes figures.
 */
export type FigureMaker = (exact: string | null) => VerifiedFigure;

/** A panel of a sheet. */
export interface SheetPanel<Properties> {
  /** Its name, which its image has too. */
  readonly name: string;
  /** Its box, in CSS px. */
  readonly box: Box;
  /** What its component is given. */
  readonly properties: Properties;
}

/** A part of a sheet. */
export interface SheetSection<Properties> {
  /** Its name, which its image has too. */
  readonly name: string;
  /** Its panels. */
  readonly panels: readonly SheetPanel<Properties>[];
}

/** What a sheet is made with. */
export interface SheetInput {
  /** Makes its figures. */
  readonly figure: FigureMaker;
  /** The language of the names it invents, as those of a model are in one. */
  readonly language: Language;
}

/** A sheet: its parts, in the order they are drawn. */
export type Sheet<Properties> = (input: SheetInput) => readonly SheetSection<Properties>[];
