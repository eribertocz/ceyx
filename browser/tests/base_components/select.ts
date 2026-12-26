/**
 * A Select used by a test as a person does: its list is made when it is reached (UXQ-6.3), so the test
 * waits for the list of that Select to be open.
 */
import { fireEvent, waitFor, within } from "@testing-library/svelte";

/** Opens `select`, a `combobox`, and gives its list. */
export async function openedList(select: HTMLElement): Promise<HTMLElement> {
  // The list scrolls to its chosen option, which a page that draws nothing cannot do.
  Object.defineProperty(HTMLElement.prototype, "scrollTo", {
    configurable: true,
    value: () => undefined,
  });
  await fireEvent.click(select);
  return waitFor(() => {
    const list = document.getElementById(select.getAttribute("aria-controls") ?? "");
    if (list === null || list.dataset["state"] !== "open") {
      throw new Error("the list is not open");
    }
    return list;
  });
}

/** Chooses the option `text` of `select`. */
export async function chooseIn(select: HTMLElement, text: string): Promise<void> {
  const list = await openedList(select);
  const option = within(list)
    .getAllByRole("option", { hidden: true })
    .find((each) => each.textContent?.trim() === text);
  if (option === undefined) {
    throw new Error(`no option ${text}`);
  }
  await fireEvent.click(option);
}
