/**
 * When another person works in the preview (NAV-21.17): with `?others` at the end of the address of a
 * folder, such as `/folders/f_north?others`, a moment after the folder opens they add a dashboard to
 * it and rename another, and later they move one away, so that the offer is seen as in a company.
 */
import type { AnotherPerson } from "../tests/shell/screens/another_person";

/** The parameter of the address that asks for another person. */
export const OTHERS = "others";

/** When they add and rename, and when they move one away, in milliseconds after the folder opens. */
const MOMENTS = { first: 2_500, second: 12_000 };

/** The folder whose entries `url` reads; none for another request. */
function folderRead(url: string): string | undefined {
  const { pathname, searchParams } = new URL(url, location.origin);
  return pathname.endsWith("/entries") ? (searchParams.get("folder") ?? undefined) : undefined;
}

/** What hears each request of the application: `person` works in the folder that opens first. */
export function atWork(person: AnotherPerson): (url: string) => void {
  let hasCome = false;
  return (url) => {
    const folder = folderRead(url);
    if (folder === undefined || hasCome) {
      return;
    }
    hasCome = true;
    setTimeout(() => {
      person.addAndRename(folder);
    }, MOMENTS.first);
    setTimeout(() => {
      person.moveAway(folder);
    }, MOMENTS.second);
  };
}
