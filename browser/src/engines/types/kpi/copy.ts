/**
 * "Copy value", an act of the menu of the value and never of its click (KPI-1.22): it puts on the
 * clipboard the exact value as text, and the figure as it is shown as HTML (DSG-4.6).
 */
import type { MenuAct } from "../../../base_components/menu";
import { plainNumber, type Decimal } from "../../../design_layer";

/** The act of the menu. */
export const COPY_VALUE: MenuAct = {
  value: "copy_value",
  text: "kpi.copy_value",
  icon: "copy",
};

/** The two forms of a copied figure. */
export interface CopiedFigure {
  /** Its exact value: ASCII minus, no grouping, no unit, the decimal mark of the person's formats. */
  readonly plain: string;
  /** The text as it is shown, as HTML. */
  readonly html: string;
}

/** The characters HTML reads as markup, and what stands for each. */
const REFERENCES: Readonly<Record<string, string>> = { "&": "&amp;", "<": "&lt;", ">": "&gt;" };

/** The two forms of the figure `exact`, shown as `shown`. */
export function copiedFigure(exact: Decimal, shown: string, formats: string): CopiedFigure {
  return {
    plain: plainNumber(exact, formats),
    html: shown.replaceAll(/[&<>]/gu, (character) => REFERENCES[character] ?? character),
  };
}

/** Puts `figure` on `clipboard`; whether the browser let it. */
export async function putOn(clipboard: Clipboard, { plain, html }: CopiedFigure): Promise<boolean> {
  const forms = { "text/plain": plain, "text/html": html };
  const blobs = Object.entries(forms).map(([type, text]) => [type, new Blob([text], { type })]);
  try {
    await clipboard.write([new ClipboardItem(Object.fromEntries(blobs) as Record<string, Blob>)]);
    return true;
  } catch {
    return false;
  }
}
