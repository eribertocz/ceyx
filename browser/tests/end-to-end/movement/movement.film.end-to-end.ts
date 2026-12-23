// The films of the movements (UXQ-5.4, excellence test case 18): each movement of UXQ-5.1 at its
// start, its 25, 50 and 75 % and its end, with its clock set by the test, in the light and in the
// dark theme (`matrix.ts`), compared pixel for pixel with the image CI drew (TST-2.7).
import { test } from "../base_components/gallery";
import { film, prepareFilm } from "./film";
import { MOVEMENTS, openMovement } from "./movements";

test.use({ timezoneId: "UTC" });

for (const movement of MOVEMENTS) {
  test(`uxq_5_4_uxq_5_1_the_film_of_${movement.name}_looks_as_approved`, async ({ page, t }) => {
    await prepareFilm(page);
    await openMovement(page, t, movement);
    await film(page, movement.name, () => movement.start(page, t));
  });
}
