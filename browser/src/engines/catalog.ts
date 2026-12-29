/**
 * The catalog of the types of panel (UXQ-3.5, CHT-2.5): the only place that names them, so that a type
 * is added, or its engine changed, without touching another one. A type is a chunk of its own, loaded
 * with the first panel that needs it (UXQ-6.3).
 */

/** The types this version draws, each with what loads its component. */
export const PANEL_TYPES = {
  kpi: () => import("./types/kpi"),
} as const;

/** A type of panel this version draws. */
export type PanelType = keyof typeof PANEL_TYPES;

/** Whether `name` is a type this version draws. */
export function isPanelType(name: string): name is PanelType {
  return Object.hasOwn(PANEL_TYPES, name);
}
