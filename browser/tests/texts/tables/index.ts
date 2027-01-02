/// <reference types="vite/client" />
/**
 * The tables of texts the catalogs must hold, one file for each area beside this one: an area brings
 * its own, and touches no other. Every file of the folder with `TABLES` is read.
 */
import type { TextTable } from "./table";

export type { TextTable } from "./table";

/** What a file of an area gives. */
interface Area {
  readonly TABLES?: readonly TextTable[];
}

/** Every file of the folder, in the order of their names. */
const AREAS = import.meta.glob<Area>("./*.ts", { eager: true });

/** The tables of texts of every area. */
export const SCREEN_TABLES: readonly TextTable[] = Object.values(AREAS).flatMap(
  ({ TABLES = [] }) => TABLES,
);
