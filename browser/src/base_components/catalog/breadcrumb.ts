/**
 * The items a Breadcrumb draws (DSG-10.3): every folder of the path, as Links, and the last as
 * text with `aria-current="page"`; under 640 px (DSG-5.6), only the Link to the parent, or the open
 * folder alone when it has no parent.
 */

/** A folder of the path. */
export interface PathFolder<Name> {
  /** Its name. */
  readonly name: Name;
  /** Its address. */
  readonly href: string;
}

/** What a Breadcrumb draws: its links, and the open folder as text unless only the parent is. */
export interface BreadcrumbItems<Name> {
  /** The folders drawn as Links, in the order of the path. */
  readonly links: readonly PathFolder<Name>[];
  /** The open folder, drawn as text; none when only the Link to the parent is drawn. */
  readonly current: PathFolder<Name> | undefined;
}

/** The items of the path `path`, root first, on a narrow screen (`narrow`) or a wider one. */
export function breadcrumbItems<Name>(
  path: readonly PathFolder<Name>[],
  narrow: boolean,
): BreadcrumbItems<Name> {
  const current = path[path.length - 1];
  const ancestors = path.slice(0, -1);
  if (!narrow) {
    return { links: ancestors, current };
  }
  const parent = ancestors[ancestors.length - 1];
  return parent === undefined ? { links: [], current } : { links: [parent], current: undefined };
}
