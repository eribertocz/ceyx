/**
 * The elements that left the page and are still held (UXQ-6.2), of all the nodes out of it. What never
 * was in the page did not leave it: a `template`, in which Svelte reads its markup, and the picture of
 * each icon that the application makes ready before it is first drawn (UXQ-5.6).
 */
import { ICON_NAMES } from "../../src/icons/names";

/** The type of a node that is an element (DOM, `Node.ELEMENT_NODE`). */
const ELEMENT = 1;

/** A node out of the page, as the protocol of Chromium gives it. */
export interface DetachedNode {
  /** Its type. */
  readonly nodeType: number;
  /** Its name, in capitals for an element. */
  readonly nodeName: string;
  /** The names and the values of its attributes, one after another. */
  readonly attributes?: readonly string[];
}

/** The icon that `node` is the picture of, by the address the build gives its file; none otherwise. */
function iconOf({ nodeName, attributes = [] }: DetachedNode): string | undefined {
  const source = attributes[attributes.indexOf("src") + 1];
  const file = nodeName === "IMG" ? source?.split("/").at(-1) : undefined;
  return ICON_NAMES.find(
    (name) =>
      file?.startsWith(`${name}-`) === true && /^[\w-]{8}\.svg$/u.test(file.slice(name.length + 1)),
  );
}

/** The elements of `nodes` that left the page, each as its name and its attributes. */
export function heldElements(nodes: readonly DetachedNode[]): string[] {
  const ready = new Set<string>();
  return nodes
    .filter((node) => node.nodeType === ELEMENT && node.nodeName !== "TEMPLATE")
    .filter((node) => {
      const icon = iconOf(node);
      if (icon === undefined || ready.has(icon)) {
        return true;
      }
      ready.add(icon);
      return false;
    })
    .map(({ nodeName, attributes = [] }) => [nodeName, ...attributes].join(" "));
}
