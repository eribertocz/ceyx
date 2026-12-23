// The list of act, icon and text of all the screens together (UXQ-1.7): no act has two icons or two
// texts, and no icon two meanings.
import { ACTS, MEANINGS, meaningOf } from "./acts";
import { expect, test } from "./walker";

test("uxq_1_7_no_act_has_two_icons_and_no_icon_two_meanings", () => {
  const read = Object.values(ACTS).flat();
  const icons = new Map<string, Set<string>>();
  for (const { icon, text } of read) {
    const known = icons.get(text) ?? new Set();
    icons.set(text, icon === "none" ? known : known.add(icon));
  }
  const twoIcons = [...icons].filter(([, known]) => known.size > 1).map(([text]) => text);
  expect(twoIcons).toEqual([]);
  const unknown = read.filter((act) => act.icon !== "none" && meaningOf(act) === undefined);
  expect(unknown).toEqual([]);
  const said = Object.values(MEANINGS).flatMap(({ texts }) => texts);
  expect(said.filter((text, index) => said.indexOf(text) !== index)).toEqual([]);
});
