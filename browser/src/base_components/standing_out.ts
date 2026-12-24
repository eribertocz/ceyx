/**
 * The items of a list or of a grid that stand out for a while (NAV-21.17), such as what another person
 * changed: they have the color of a selected one, which then fades.
 */
export interface StandingOut {
  /** Whether the item of `key` stands out, now or a while ago. */
  readonly holds: (key: string) => boolean;
  /** Whether they have the color now. */
  readonly isTinted: boolean;
  /** The key of the item to bring into sight; none when one of them is. */
  readonly sought: string | undefined;
}
