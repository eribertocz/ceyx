/**
 * Densities and pointer targets (DSG-5.4). The two densities are the attribute `data-density`
 * of the tokens' stylesheet (row 44 px comfortable, 32 px compact). Two custom properties are
 * added for the components: `--target`, the least size of a pointer target, 24 CSS px; and
 * `--row-target`, the height of a row that is a target, the row of its density. On a coarse
 * pointer (`pointer: coarse`) a target is at least 44 × 44 CSS px, and rows that are targets keep
 * the 44 px of comfortable in compact too. The heights are in `rem` (DSG-4.7).
 */

/** The stylesheet of the pointer targets, to follow the stylesheet of the tokens. */
export const densityStylesheet: string = [
  ":root {\n  --target: var(--space-24);\n}\n",
  "[data-density] {\n  --row-target: var(--row);\n}\n",
  "@media (pointer: coarse) {\n",
  "  :root {\n    --target: var(--row-comfortable);\n  }\n",
  "  [data-density] {\n    --row-target: var(--row-comfortable);\n  }\n",
  "}\n",
].join("");
