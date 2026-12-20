/**
 * The catalog of base components (DSG-10.1, DSG-10.3): the only pieces a screen is drawn with.
 * Every component marks the element that holds all its parts with `data-component` and its name,
 * so that a test of a screen finds every interactive element that is not inside one.
 */

/** The components of the catalog, each with the version that brought it (DSG-10.3). */
export const COMPONENTS = {
  button: "0.2.0",
  "icon-button": "0.2.0",
  link: "0.2.0",
  "segmented-control": "0.2.0",
  "menu-button": "0.2.0",
  menu: "0.2.0",
  select: "0.2.0",
  dialog: "0.2.0",
  tooltip: "0.2.0",
  notice: "0.2.0",
  checkbox: "0.3.0",
  "radio-group": "0.3.0",
  "text-field": "0.3.0",
  "search-field": "0.3.0",
  tree: "0.3.0",
  "list-with-columns": "0.3.0",
  card: "0.3.0",
  breadcrumb: "0.3.0",
  "load-more": "0.3.0",
  "file-chooser": "0.3.0",
} as const;

/** The name of a component of the catalog. */
export type ComponentName = keyof typeof COMPONENTS;

/** The attribute that names the component an element belongs to. */
export const COMPONENT_ATTRIBUTE = "data-component";

/** The elements a person can act on or reach with the keyboard, native or by their role. */
const INTERACTIVE = [
  "a[href]",
  "button",
  "input",
  "select",
  "textarea",
  "summary",
  "[contenteditable]",
  "[tabindex]",
  ...[
    "button",
    "checkbox",
    "combobox",
    "link",
    "listbox",
    "menu",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "option",
    "radio",
    "radiogroup",
    "searchbox",
    "slider",
    "switch",
    "tab",
    "textbox",
    "tree",
    "treeitem",
  ].map((role) => `[role="${role}"]`),
].join(", ");

/** Whether `name` names a component of the catalog. */
function isComponentName(name: string): name is ComponentName {
  return Object.hasOwn(COMPONENTS, name);
}

/** How a failing test names an element: its tag, with its role and type when it has them. */
function elementName(element: Element): string {
  const parts = [element.tagName.toLowerCase()];
  for (const attribute of ["role", "type"]) {
    const value = element.getAttribute(attribute);
    if (value !== null) {
      parts.push(`[${attribute}="${value}"]`);
    }
  }
  return parts.join("");
}

/** Whether `element` is inside a component of the catalog, or is one. */
function isInsideComponent(element: Element): boolean {
  const owner = element.closest(`[${COMPONENT_ATTRIBUTE}]`);
  const name = owner?.getAttribute(COMPONENT_ATTRIBUTE);
  return name !== null && name !== undefined && isComponentName(name);
}

/**
 * The interactive elements under `root` that no component of the catalog draws, each by its
 * name, in the order of the document (DSG-10.1, components test case 1); none for a screen drawn
 * only with the catalog.
 */
export function elementsOutsideTheCatalog(root: ParentNode): readonly string[] {
  return Array.from(root.querySelectorAll(INTERACTIVE))
    .filter((element) => !isInsideComponent(element))
    .map(elementName);
}

/** The text of the elements `ids` name, joined. */
function textOfIds(element: Element, ids: string): string {
  const document = element.ownerDocument;
  return ids
    .split(/\s+/)
    .map((id) => document.getElementById(id)?.textContent ?? "")
    .join(" ")
    .trim();
}

/** The labels of a form control. */
function labelsOf(element: Element): string {
  const labels: readonly HTMLLabelElement[] =
    element instanceof HTMLInputElement ||
    element instanceof HTMLSelectElement ||
    element instanceof HTMLTextAreaElement
      ? Array.from(element.labels ?? [])
      : [];
  return labels
    .map((label) => label.textContent ?? "")
    .join(" ")
    .trim();
}

/** Whether `element` takes its name from its content when it has no other. */
function namedByContent(element: Element): boolean {
  return !(
    element instanceof HTMLInputElement ||
    element instanceof HTMLSelectElement ||
    element instanceof HTMLTextAreaElement
  );
}

/** Whether `element` has an accessible name, by any of the ways a screen reader reads one. */
function hasName(element: Element): boolean {
  const labelledBy = element.getAttribute("aria-labelledby");
  const names = [
    element.getAttribute("aria-label")?.trim() ?? "",
    labelledBy === null ? "" : textOfIds(element, labelledBy),
    labelsOf(element),
    namedByContent(element) ? (element.textContent?.trim() ?? "") : "",
  ];
  return names.some((name) => name !== "");
}

/**
 * The interactive elements under `root` that have no accessible name, each by its name, in the
 * order of the document (DSG-10.2); an icon button without the text of its tooltip is one
 * (components test case 3).
 */
export function elementsWithoutAName(root: ParentNode): readonly string[] {
  return Array.from(root.querySelectorAll(INTERACTIVE))
    .filter((element) => !hasName(element))
    .map(elementName);
}
