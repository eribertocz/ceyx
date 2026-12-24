// The two hands of a walk (UXQ-1.9): one that points and one that has the keyboard alone. A task is
// written once, with a hand, and done with each. A hand counts its presses, without those that type
// a value or choose it from a list.
import type { Locator, Page } from "@playwright/test";

import { expect } from "../base_components/gallery";

/** What does a task. */
export interface Hand {
  /** How many presses it made that count. */
  readonly presses: number;
  /** Presses `control`, which counts. */
  press(control: Locator): Promise<void>;
  /** Chooses `value` in a list or a group, which does not count. */
  choose(value: Locator): Promise<void>;
  /** Types `text` in `field`, in the place of what it holds, which does not count. */
  type(field: Locator, text: string): Promise<void>;
}

/** The hand that points. */
export class Pointer implements Hand {
  presses = 0;

  async press(control: Locator): Promise<void> {
    await control.click();
    this.presses += 1;
  }

  async choose(value: Locator): Promise<void> {
    await value.click();
  }

  async type(field: Locator, text: string): Promise<void> {
    await field.fill(text);
  }
}

/** The most steps of the keyboard to a control: more, and it cannot be reached. */
const MOST_STEPS = 200;

/** How a control is reached: through the keyboard's own stops, or inside a widget by its arrows. */
interface Way {
  /** The key that goes to the next one. */
  readonly key: string;
  /** The key that goes back, for a widget that stops at its end, as the radio buttons of WebKit. */
  readonly back?: string;
  /** The widget the arrows move in, which Tab reaches first; none for a stop of its own. */
  readonly widget?: string;
}

/** The way to a control of each role that is not a stop of its own. */
const WAYS: Readonly<Record<string, Way>> = {
  menuitem: { key: "ArrowDown", widget: "[role='menu']" },
  option: { key: "ArrowDown", widget: "[role='listbox'], [role='combobox']" },
  treeitem: { key: "ArrowDown", widget: "[role='tree']" },
  radio: { key: "ArrowRight", back: "ArrowLeft", widget: "[role='radiogroup']" },
};

/** A dialog of either kind. */
const DIALOG = "[role='dialog'], [role='alertdialog']";

/** Whether the focus of the keyboard is on `element`, or on the item its widget says. */
function hasTheFocus(element: Element): boolean {
  const { activeElement } = document;
  const active = activeElement?.getAttribute("aria-activedescendant") ?? "";
  return (
    activeElement === element ||
    (active !== "" && element.id === active) ||
    (element.matches("label") && activeElement !== null && element.contains(activeElement))
  );
}

/** Whether the focus is inside the widget `selector` names around `element`. */
function isInWidget(element: Element, selector: string): boolean {
  const { activeElement } = document;
  const widget = element.closest(selector);
  return activeElement !== null && (widget?.contains(activeElement) ?? false);
}

/** The hand that has the keyboard alone. The arrow that reaches a radio button chooses it too. */
export class Keyboard implements Hand {
  presses = 0;
  readonly #page: Page;

  /** The hand on the keyboard of `page`. */
  constructor(page: Page) {
    this.#page = page;
  }

  async press(control: Locator): Promise<void> {
    await this.#reach(control);
    if ((await roleOf(control)) !== "radio") {
      await this.#page.keyboard.press("Enter");
    }
    this.presses += 1;
  }

  async choose(value: Locator): Promise<void> {
    await this.#reach(value);
    const role = await roleOf(value);
    if (role !== "radio") {
      await this.#page.keyboard.press(role === "checkbox" ? "Space" : "Enter");
    }
  }

  async type(field: Locator, text: string): Promise<void> {
    await this.#reach(field);
    await this.#page.keyboard.press("ControlOrMeta+a");
    await this.#page.keyboard.type(text);
  }

  /** Brings the focus to `control` as a person does: by Tab, then by the arrows of its widget. */
  async #reach(control: Locator): Promise<void> {
    await expect(control).toBeVisible();
    // A dialog takes the focus as it opens: a person goes on from there, and never before.
    if (await control.evaluate((element, dialog) => element.closest(dialog) !== null, DIALOG)) {
      await expect.poll(() => control.evaluate(isInWidget, DIALOG)).toBe(true);
    }
    const way = WAYS[await roleOf(control)];
    if (way?.widget !== undefined) {
      const { widget } = way;
      await this.#step("Tab", () => control.evaluate(isInWidget, widget));
    }
    await this.#step(way?.key ?? "Tab", () => control.evaluate(hasTheFocus), way?.back);
  }

  /** Presses `key` until `isThere`, and `back` from where `key` moves the focus no more. */
  async #step(key: string, isThere: () => Promise<boolean>, back?: string): Promise<void> {
    let pressed = key;
    for (let step = 0; step < MOST_STEPS; step += 1) {
      if (await isThere()) {
        return;
      }
      const before = await this.#page.evaluateHandle(() => document.activeElement);
      await this.#page.keyboard.press(pressed);
      if (back !== undefined && (await before.evaluate((old) => old === document.activeElement))) {
        pressed = back;
      }
    }
    throw new Error(`${String(MOST_STEPS)} presses of ${key} do not reach the control`);
  }
}

/** The role of `control`, as its element gives it. */
function roleOf(control: Locator): Promise<string> {
  return control.evaluate(
    (element) =>
      element.getAttribute("role") ??
      (element instanceof HTMLInputElement ? element.type : element.localName),
  );
}
