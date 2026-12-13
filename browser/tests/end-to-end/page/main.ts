// Mounts the page made only for the tests in a real browser (TST-2.5 kinds 9 to 11) into the
// element `page` of `index.html`.
import { mount } from "svelte";

import TestPage from "./TestPage.svelte";

const target = document.getElementById("page");
if (target !== null) {
  mount(TestPage, { target, props: { label: "counter" } });
}
