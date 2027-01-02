/**
 * The sheets of the types (UXQ-3.1): each from the folder of its type, one for every type the catalog
 * has, or this does not compile. The figures of a sheet are invented (TST-1.5): the gallery makes
 * them, as in the application only the module Receipt does.
 */
import { verifiedFigure, type VerifiedFigure } from "../src/chart_format";
import type { PanelType } from "../src/engines";
import { sheet as kpi } from "../src/engines/types/kpi/sheet";

/** The sheet of each type. */
export const SHEETS = { kpi } as const satisfies Readonly<Record<PanelType, unknown>>;

/** The invented figure `exact`. */
export function inventedFigure(exact: string | null): VerifiedFigure {
  const figure = verifiedFigure(exact);
  if (figure === undefined) {
    throw new Error(`the sheet has a figure that is not a number: ${String(exact)}`);
  }
  return figure;
}
