/**
 * What a screen offers to show (NAV-21.17), such as what another person changed: one at a time, in the
 * place of the notices, for as long as it can be taken.
 */
import type { Text } from "../../base_components";

/** An offer of a screen. */
export interface ShownOffer {
  /** What is offered, in one line. */
  readonly message: Text;
  /** The names of what it is about, as people wrote them; none when they are not known. */
  readonly names: readonly string[];
  /** The text of the Button that shows it. */
  readonly act: Text;
  /** Shows it. */
  readonly onTake: () => void;
  /** Closes the offer. */
  readonly onClose: () => void;
}
