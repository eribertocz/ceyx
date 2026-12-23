// What sticks while the content moves under it (UXQ-1.5): the header of a list, the column of the
// folders and the index of Preferences stand right under the top bar and the lines it has, however
// many lines the words of the read-only line take.
import { expect, test } from "./walker";

/** The screens with a part that sticks, each with a company long enough to scroll. */
const SCREENS = [
  { at: "/folders" },
  { at: "/administration/folders" },
  { at: "/administration/activity" },
  { at: "/preferences" },
];

for (const { at } of SCREENS) {
  for (const is of [[], ["development", "read-only"]] as const) {
    const state = is.length === 0 ? "as_usual" : "under_the_read_only_line";
    test(`uxq_1_5_what_sticks_on${at.replaceAll("/", "_")}_is_never_covered_${state}`, async ({
      walker,
      page,
    }) => {
      for (const width of [390, 834, 1440]) {
        await walker.open({ at, is, width });
        await walker.rest();
        await page.setViewportSize({ width, height: 320 });
        const covered = await page.evaluate(async () => {
          const drawn = () => new Promise((resolve) => requestAnimationFrame(resolve));
          const found: string[] = [];
          const sticking = [...document.querySelectorAll<HTMLElement>("main *")].filter(
            (part) => getComputedStyle(part).position === "sticky" && part.checkVisibility(),
          );
          for (let y = 0; y < document.documentElement.scrollHeight - innerHeight; y += 40) {
            scrollTo({ top: y, behavior: "instant" });
            await drawn();
            const under = document.querySelector("header")?.getBoundingClientRect().bottom ?? 0;
            for (const part of sticking) {
              const box = part.parentElement?.getBoundingClientRect();
              const { top, height } = part.getBoundingClientRect();
              // Once its own part of the page leaves, it leaves with it.
              if (box !== undefined && box.bottom - height > under + 1 && top < under - 1) {
                found.push(`${part.className} at ${String(top)} under ${String(under)}`);
              }
            }
          }
          return found;
        });
        expect(covered).toEqual([]);
      }
    });
  }
}
