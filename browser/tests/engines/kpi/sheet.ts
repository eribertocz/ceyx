/** The sheet of the KPI card, as the gallery makes it, for the tests of its components. */
import { inventedFigure } from "../../../gallery/sheets";
import type { SheetSection } from "../../../src/engines/sheet";
import { sheet, type KpiSheetPanel } from "../../../src/engines/types/kpi/sheet";
import type { Language } from "../../../src/texts";

export type { KpiSheetPanel };

/** The sheet in `language`. */
export function sheetOf(language: Language): readonly SheetSection<KpiSheetPanel>[] {
  return sheet({ figure: inventedFigure, language });
}
