// What the tests of the room of each part measure in the page (UXQ-1.5, DSG-10.3, NAV-14.3,
// NAV-21.1): the lists in their cards, the rows of Preferences, the top bar, and what is drawn over
// the bars while a dialog is open. Each function runs in the page and gives one line for each part
// that misses its rule, so it uses nothing of this module.

/** What leaves the card of its List with columns, and each text that leaves its cell. */
export function outOfCard(): string[] {
  const found: string[] = [];
  const isRead = (element: Element): boolean => {
    for (let each: Element | null = element; each !== null; each = each.parentElement) {
      if (getComputedStyle(each).clipPath === "inset(50%)") {
        return false;
      }
    }
    return element.checkVisibility({ visibilityProperty: true });
  };
  for (const list of document.querySelectorAll("[data-component='list-with-columns']")) {
    const card = list.getBoundingClientRect();
    const parts = "[role='cell'], [role='columnheader'], button, a[href], input, .ceyx-chip";
    for (const part of list.querySelectorAll(parts)) {
      const box = part.getBoundingClientRect();
      const over = Math.max(box.right - card.right, card.left - box.left);
      if (isRead(part) && over > 0.5) {
        const name = (part.getAttribute("aria-label") ?? part.textContent ?? "").trim();
        found.push(
          `${list.getAttribute("aria-label") ?? ""}: "${name}" is ${over.toFixed(1)} px out`,
        );
      }
    }
    for (const header of list.querySelectorAll("[role='columnheader']")) {
      if (isRead(header) && header.scrollWidth > header.clientWidth + 1) {
        found.push(`${list.getAttribute("aria-label") ?? ""}: "${header.textContent}" is cut`);
      }
    }
  }
  return found;
}

/** The labels and hints of Preferences that take more than two lines beside their control. */
export function pressedLabels(): string[] {
  const found: string[] = [];
  for (const control of document.querySelectorAll(
    "main .row :is(.ceyx-segments:not([aria-hidden] *), [role='combobox'])",
  )) {
    const row = control.closest(".row");
    const beside = control.getBoundingClientRect();
    for (const text of row?.querySelectorAll("[data-part='label'], .hint") ?? []) {
      const range = document.createRange();
      range.selectNodeContents(text);
      const tops = new Set([...range.getClientRects()].map(({ top }) => Math.round(top)));
      const isBeside = text.getBoundingClientRect().right <= beside.left;
      if (isBeside && tops.size > 2) {
        found.push(`"${(text.textContent ?? "").trim()}" takes ${String(tops.size)} lines`);
      }
    }
  }
  return found;
}

/** What the top bar misses: one line, the names of its path whole, and nothing over another. */
export function brokenTopBar(): string[] {
  const found: string[] = [];
  const names = [
    ...document.querySelectorAll("header [data-component='breadcrumb'] :is(a, [aria-current])"),
  ].filter((name) => name.checkVisibility({ visibilityProperty: true }));
  const middles = names.map((name) => {
    const { top, bottom } = name.getBoundingClientRect();
    return (top + bottom) / 2;
  });
  if (Math.max(...middles) - Math.min(...middles) > 4) {
    found.push("the path takes more than one line");
  }
  if (names.length === 0) {
    found.push("the top bar has no name");
  }
  const menu = document.querySelector("header .menu")?.getBoundingClientRect();
  const search = document.querySelector("header .search")?.getBoundingClientRect();
  const end = search ?? menu;
  for (const name of names) {
    const box = name.getBoundingClientRect();
    const range = document.createRange();
    range.selectNodeContents(name);
    const { paddingInlineStart, paddingInlineEnd } = getComputedStyle(name);
    const given =
      box.width - Number.parseFloat(paddingInlineStart) - Number.parseFloat(paddingInlineEnd);
    const said = (name.textContent ?? "").trim();
    // In parts of a pixel: an ellipsis is drawn for any of them, and `scrollWidth` does not tell it.
    const lack = range.getBoundingClientRect().width - given;
    if (lack > 0.01) {
      found.push(`"${said}" is cut: it lacks ${lack.toFixed(3)} px`);
    }
    if (end !== undefined && box.right > end.left + 1) {
      found.push(`"${said}" is under what follows it`);
    }
  }
  if (menu !== undefined && menu.right > innerWidth) {
    found.push("the menu leaves the window");
  }
  return found;
}

/** What of the open dialog is not on top: its corners, and its scrim over each bar. */
export function underTheBars(): string[] {
  const found: string[] = [];
  const dialog = document.querySelector("[role='dialog'], [role='alertdialog']");
  if (dialog === null) {
    return ["no dialog is open"];
  }
  const { left, right, top, bottom } = dialog.getBoundingClientRect();
  // Inside the round of a corner.
  const inset = 12;
  for (const [x, y] of [
    [left + inset, top + inset],
    [right - inset, top + inset],
    [left + inset, bottom - inset],
    [right - inset, bottom - inset],
  ] as const) {
    if (!dialog.contains(document.elementFromPoint(x, y))) {
      found.push(`the corner at ${x.toFixed(0)}, ${y.toFixed(0)} is covered`);
    }
  }
  for (const bar of document.querySelectorAll("nav.bar, header.ceyx-top")) {
    const box = bar.getBoundingClientRect();
    for (const share of [0.1, 0.5, 0.9]) {
      const [x, y] = [box.left + box.width * share, box.top + Math.min(20, box.height / 2)];
      if (bar.contains(document.elementFromPoint(x, y))) {
        found.push(
          `<${bar.localName}> is drawn over the scrim at ${x.toFixed(0)}, ${y.toFixed(0)}`,
        );
      }
    }
  }
  return found;
}
