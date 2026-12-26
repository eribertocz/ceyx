/**
 * What a Select and its list say to each other (DSG-10.3): the list is a chunk of its own, made when
 * the Select is reached, and gives the machine that opens it and moves in it.
 */
import type { UseSelectReturn } from "@ark-ui/svelte";

/** An option of the list, with its text written. */
export interface SelectItem {
  /** The value it chooses. */
  readonly value: string;
  /** Its text, in the language of the interface. */
  readonly label: string;
  /** Whether it cannot be chosen now. */
  readonly disabled: boolean;
}

/** What opens the list, moves in it and chooses. */
export type SelectMachine = UseSelectReturn<SelectItem>;

/** The list of a Select, as its chunk gives it. */
export type SelectListComponent = typeof import("./opened").SelectList;
