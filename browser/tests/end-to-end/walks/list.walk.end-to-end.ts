// The list of act, icon and text of all the screens together (UXQ-1.7): no act has two icons or two
// texts, and no icon two meanings.
import { ACTS, MEANINGS, meaningOf, twoIcons } from "./acts";
import { expect, test } from "./walker";

test("uxq_1_7_no_act_has_two_icons_and_no_icon_two_meanings", () => {
  expect(twoIcons(ACTS)).toEqual([]);
  const read = Object.values(ACTS).flat();
  const unknown = read.filter((act) => act.icon !== "none" && meaningOf(act) === undefined);
  expect(unknown).toEqual([]);
  const said = Object.values(MEANINGS).flatMap(({ texts }) => texts);
  expect(said.filter((text, index) => said.indexOf(text) !== index)).toEqual([]);
});

test("uxq_1_7_test_case_7_rename_with_another_icon_is_named_with_both_places", () => {
  const rename = { icon: "pencil", text: "Rename" };
  const wrong = { icon: "tag", text: "Rename" };
  expect(twoIcons({ folders: [rename], "a test page": [wrong] })).toEqual([
    '"Rename" has pencil in folders and tag in a test page',
  ]);
  expect(meaningOf(wrong)).toBeUndefined();
});
