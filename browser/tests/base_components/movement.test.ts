// @vitest-environment jsdom
// The grammar of movement, the part of the scripts (UXQ-5.1, UXQ-5.2, DSG-7.3): what is played,
// from where and for how long; the picture a thing leaves while it goes, out of reach; a dialog
// closed in the middle of its opening; the items of a list; and reduced motion, only opacity.
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import {
  choicesArrive,
  dialogMovement,
  ListMovement,
  play,
  putAtHeight,
  screenArrives,
  showMark,
  slideFrom,
  slideMark,
  slideOnceDrawn,
} from "../../src/base_components/movement";
import { ghostOf, removeAfter } from "../../src/base_components/movement/ghost";
import {
  lightMovement,
  riseMovement,
  turnMovement,
  wordsMovement,
} from "../../src/base_components/movement/rise";
import {
  EASING_ENTER,
  EASING_EXIT,
  EASING_MOVE,
  MOVE_DURATION,
  OPEN_DURATION,
  TOUCH_DURATION,
} from "../../src/base_components/timing";

/** A movement played in a test: what moved, its frames and its time. */
interface Played {
  readonly element: Element;
  readonly frames: readonly Keyframe[];
  readonly options: KeyframeAnimationOptions;
  readonly animation: FakeAnimation;
}

/** An animation whose progress and end the test sets. */
class FakeAnimation extends EventTarget {
  progress: number | null = 0;
  isCanceled = false;
  readonly effect: { target: Element; getComputedTiming: () => { progress: number | null } };
  constructor(target: Element) {
    super();
    this.effect = { target, getComputedTiming: () => ({ progress: this.progress }) };
  }
  cancel(): void {
    this.isCanceled = true;
    this.dispatchEvent(new Event("cancel"));
  }
}

const played: Played[] = [];

beforeEach(() => {
  Element.prototype.animate = function (this: Element, frames, options) {
    const animation = new FakeAnimation(this);
    played.push({
      element: this,
      frames: frames as Keyframe[],
      options: options as KeyframeAnimationOptions,
      animation,
    });
    return animation as unknown as Animation;
  };
  Element.prototype.getAnimations = function (this: Element, options) {
    const isInside = (element: Element): boolean =>
      element === this || (options?.subtree === true && this.contains(element));
    return played
      .filter((each) => isInside(each.element) && !each.animation.isCanceled)
      .map((each) => each.animation as unknown as Animation);
  };
});

afterEach(() => {
  played.length = 0;
  document.body.replaceChildren();
  Reflect.deleteProperty(Element.prototype, "animate");
  Reflect.deleteProperty(Element.prototype, "getAnimations");
  document.documentElement.removeAttribute("data-motion");
  vi.restoreAllMocks();
});

/** An element of `html` in the page. */
function drawn(html: string): HTMLElement {
  const holder = document.createElement("div");
  holder.innerHTML = html;
  const element = holder.firstElementChild;
  if (!(element instanceof HTMLElement)) {
    throw new Error("nothing drawn");
  }
  document.body.append(element);
  return element;
}

/** Says that `element` is at `left` and `top`, 100 by 40 px. */
function placed(element: Element, left: number, top: number, width = 100): void {
  element.getBoundingClientRect = () => new DOMRect(left, top, width, 40);
}

describe("a movement (UXQ-5.1, DSG-7.3)", () => {
  test("uxq_5_1_another_screen_fades_and_rises_8_px", () => {
    screenArrives(drawn("<main></main>"));
    expect(played[0]?.frames).toEqual([
      { opacity: 0, transform: "translateY(8px)" },
      { opacity: 1, transform: "none" },
    ]);
    const enter = { duration: OPEN_DURATION, easing: EASING_ENTER };
    expect(played[0]?.options).toEqual({ ...enter, fill: "forwards" });
  });

  test("uxq_5_3_another_screen_stays_a_layer_until_nothing_else_moves", () => {
    screenArrives(drawn("<main></main>"));
    const arriving = played[0]?.animation;
    expect(arriving?.isCanceled).toBe(false);
    arriving?.dispatchEvent(new Event("finish"));
    expect(arriving?.isCanceled).toBe(true);
  });

  test("uxq_5_4_the_test_case_18_under_reduced_motion_only_opacity_changes_for_less_time", () => {
    document.documentElement.setAttribute("data-motion", "reduced");
    const main = drawn("<main></main>");
    screenArrives(main);
    expect(played[0]?.frames).toEqual([{ opacity: 0 }, { opacity: 1 }]);
    expect(played[0]?.options.duration).toBe(TOUCH_DURATION);
    placed(main, 0, 0);
    slideMark(main, new DOMRect(40, 0, 100, 40));
    expect(slideFrom([{ element: main, old: 56 }])).toBeUndefined();
    expect(played).toHaveLength(1);
  });

  test("uxq_5_2_a_page_that_moves_nothing_still_does_the_act", () => {
    Reflect.deleteProperty(Element.prototype, "animate");
    const main = drawn("<main></main>");
    const way = { from: { opacity: 0 }, to: { opacity: 1 }, duration: 1, easing: "linear" };
    expect(play(main, way)).toBeUndefined();
    const list = drawn('<ul><li data-key="a"></li></ul>');
    const movement = new ListMovement();
    movement.keep(list);
    movement.move(list);
    expect(dialogMovement(main).destroy()).toBeUndefined();
  });
});

describe("the choices of a screen (REL-6.1, UXQ-5.1)", () => {
  test("uxq_5_1_each_fades_and_rises_8_px_30_ms_after_the_one_before", () => {
    choicesArrive([drawn("<i></i>"), drawn("<i></i>"), drawn("<i></i>")]);
    expect(played.map(({ options }) => options)).toEqual(
      [0, 30, 60].map((delay) => ({
        duration: MOVE_DURATION,
        easing: EASING_ENTER,
        delay,
        fill: "backwards",
      })),
    );
    expect(played[2]?.frames[0]).toEqual({ opacity: 0, transform: "translateY(8px)" });
  });

  test("rel_6_1_test_case_30a_under_reduced_motion_every_one_is_there_from_the_first_frame", () => {
    document.documentElement.setAttribute("data-motion", "reduced");
    choicesArrive([drawn("<i></i>"), drawn("<i></i>")]);
    expect(played).toEqual([]);
  });

  test("rel_6_1_the_light_is_at_once_at_its_first_row_and_goes_by_itself_to_the_next", () => {
    const light = drawn("<i></i>");
    const still = vi.spyOn(light, "toggleAttribute");
    light.style.opacity = "0";
    putAtHeight(light, 34, true);
    expect(still.mock.calls).toEqual([["data-still", true]]);
    expect(light.style.getPropertyValue("--height")).toBe("34px");
    expect(light.hasAttribute("data-still")).toBe(false);
    light.style.opacity = "1";
    putAtHeight(light, 102, true);
    putAtHeight(light, 170, false);
    expect(still.mock.calls.slice(1)).toEqual([
      ["data-still", false],
      ["data-still", false],
    ]);
    expect(light.style.getPropertyValue("--height")).toBe("170px");
  });

  test("uxq_5_2_a_surface_that_was_fading_out_comes_back_from_the_opacity_it_had", () => {
    const mark = drawn("<i></i>");
    showMark(mark, 0.4);
    expect(played[0]?.frames).toEqual([{ opacity: 0.4 }, { opacity: 1 }]);
    expect(played[0]?.options).toEqual({ duration: TOUCH_DURATION, easing: EASING_ENTER });
    showMark(mark, 1);
    expect(played).toHaveLength(1);
  });
});

describe("what slides (UXQ-5.1)", () => {
  test("uxq_5_1_the_mark_slides_from_the_old_item_to_the_new_one", () => {
    const mark = drawn("<span></span>");
    placed(mark, 100, 10, 50);
    slideMark(mark, new DOMRect(0, 10, 100, 40));
    expect(played[0]?.frames).toEqual([
      { transform: "translate(-100px, 0px) scale(2, 1)" },
      { transform: "none" },
    ]);
    expect(played[0]?.options).toEqual({ duration: OPEN_DURATION, easing: EASING_MOVE });
    slideMark(mark, new DOMRect(0, 10, 0, 0));
    expect(played).toHaveLength(1);
  });

  test("uxq_5_2_a_mark_stays_where_it_was_until_what_the_press_opened_is_drawn", async () => {
    const mark = drawn("<span></span>");
    placed(mark, 100, 10, 50);
    slideOnceDrawn(mark, new DOMRect(0, 10, 100, 40));
    expect(played).toHaveLength(0);
    await vi.waitFor(() => {
      expect(mark.style.transform).toMatch(/^translate\(-100px/u);
    });
    expect(played).toHaveLength(0);
    await vi.waitFor(() => {
      expect(played).toHaveLength(1);
    });
    expect(mark.style.transform).toBe("");
    expect(played[0]?.frames[0]).toEqual({ transform: "translate(-100px, 0px) scale(2, 1)" });
  });

  test("prf_3_26_where_a_mark_goes_is_measured_in_the_frame_that_draws_it_not_in_the_press", async () => {
    const mark = drawn("<span></span>");
    placed(mark, 100, 10, 50);
    const measured = vi.spyOn(mark, "getBoundingClientRect");
    slideOnceDrawn(mark, new DOMRect(0, 10, 100, 40));
    await Promise.resolve();
    expect(measured).not.toHaveBeenCalled();
    await vi.waitFor(() => {
      expect(measured).toHaveBeenCalledOnce();
    });
  });

  test("uxq_5_1_the_content_slides_from_where_it_was_when_the_bar_changes", () => {
    const [top, content] = [drawn("<header></header>"), drawn("<main></main>")];
    placed(top, 56, 0);
    placed(content, 240, 0);
    expect(slideFrom([{ element: content, old: 240 }])).toBeUndefined();
    expect(slideFrom([{ element: top, old: 240 }])).toBeDefined();
    expect(played[0]?.frames[0]).toEqual({ transform: "translateX(184px)" });
    slideFrom([{ element: top, old: 100 }]);
    expect(played[0]?.animation.isCanceled).toBe(true);
  });
});

describe("the picture of what left (UXQ-5.2)", () => {
  test("uxq_5_2_it_is_out_of_reach_and_no_longer_something_of_the_page", () => {
    const form = drawn(
      '<section id="one" role="dialog" aria-label="Rename"><input name="name" /><a href="/">Home</a></section>',
    );
    const field = form.querySelector("input");
    if (field !== null) {
      field.value = "Sales";
    }
    const ghost = ghostOf(form);
    expect(ghost.getAttributeNames().toSorted()).toEqual(["aria-hidden", "data-leaving"]);
    expect(ghost.inert).toBe(true);
    expect(ghost.querySelector("input")?.value).toBe("Sales");
    expect(ghost.querySelector("a")?.hasAttribute("href")).toBe(false);
  });

  test("uxq_6_2_it_leaves_the_page_when_its_movement_ends_or_is_canceled", () => {
    for (const end of ["finish", "cancel"]) {
      const ghost = drawn("<div></div>");
      const movement = new FakeAnimation(document.body);
      removeAfter(ghost, movement as unknown as Animation);
      expect(ghost.isConnected).toBe(true);
      movement.dispatchEvent(new Event(end));
      expect(ghost.isConnected).toBe(false);
    }
    const still = drawn("<div></div>");
    removeAfter(still, undefined);
    expect(still.isConnected).toBe(false);
  });
});

describe("a dialog (UXQ-5.1, UXQ-5.2, excellence test case 15)", () => {
  /** A dialog in the page, with its scrim, and what is inside it. */
  function dialog(isSheet = false): { readonly inside: HTMLElement; remove: () => void } {
    const scrim = drawn('<div class="ceyx-dialog-backdrop"></div>');
    const positioner = drawn(
      '<div class="ceyx-dialog-positioner"><div class="ceyx-dialog"><h2>Move</h2><p>Text</p></div></div>',
    );
    positioner.toggleAttribute("data-sheet", isSheet);
    const inside = positioner.querySelector("h2");
    if (inside === null) {
      throw new Error("no dialog");
    }
    return {
      inside,
      remove: () => {
        scrim.remove();
        positioner.remove();
      },
    };
  }

  /** The pictures in the page. */
  function pictures(): HTMLElement[] {
    return [...document.querySelectorAll<HTMLElement>("body > [data-leaving]")];
  }

  test("uxq_5_1_a_scrim_that_comes_after_the_dialog_fades_and_nothing_else_is_taken_for_it", async () => {
    const page = drawn('<div class="frame"></div>');
    const { inside, remove } = dialog();
    const scrim = document.querySelector(".ceyx-dialog-backdrop");
    scrim?.remove();
    const movement = dialogMovement(inside);
    expect(played).toHaveLength(1);
    if (scrim !== null) {
      inside.closest(".ceyx-dialog-positioner")?.before(scrim);
    }
    await Promise.resolve();
    expect(played[1]?.element).toBe(scrim);
    movement.destroy();
    expect(pictures().some((picture) => picture.className === page.className)).toBe(false);
    page.remove();
    remove();
  });

  test("uxq_5_1_it_rises_and_grows_with_its_opacity_while_the_scrim_fades", () => {
    dialogMovement(dialog().inside);
    expect(played.map((each) => each.frames)).toEqual([
      [
        { opacity: 0, transform: "translateY(8px) scale(0.98)" },
        { opacity: 1, transform: "translateY(0px) scale(1)" },
      ],
      [{ opacity: 0 }, { opacity: 1 }],
    ]);
  });

  test("uxq_5_1_under_640_px_it_comes_up_from_the_lower_edge", () => {
    dialogMovement(dialog(true).inside);
    expect(played[0]?.frames).toEqual([
      { opacity: 1, transform: "translateY(100%)" },
      { opacity: 1, transform: "translateY(0%)" },
    ]);
  });

  test("uxq_5_2_the_test_case_15_closed_at_25_percent_it_goes_back_from_there", () => {
    const shown = dialog();
    const movement = dialogMovement(shown.inside);
    const [opening] = played;
    if (opening !== undefined) {
      opening.animation.progress = 0.25;
    }
    movement.destroy();
    shown.remove();
    expect(pictures()).toHaveLength(2);
    const closing = played.slice(2);
    expect(closing[0]?.frames).toEqual([
      { opacity: 0.25, transform: "translateY(6px) scale(0.985)" },
      { opacity: 0, transform: "translateY(8px) scale(0.98)" },
    ]);
    expect(closing[0]?.options).toEqual({ duration: TOUCH_DURATION, easing: EASING_EXIT });
    expect(closing[1]?.frames).toEqual([{ opacity: 0.25 }, { opacity: 0 }]);
    for (const { animation } of closing) {
      animation.dispatchEvent(new Event("finish"));
    }
    expect(pictures()).toHaveLength(0);
  });

  test("uxq_5_2_opened_again_while_it_goes_it_goes_on_from_where_it_is", () => {
    const first = dialog();
    const movement = dialogMovement(first.inside);
    for (const { animation } of played) {
      animation.progress = null;
    }
    movement.destroy();
    first.remove();
    for (const { animation } of played) {
      animation.progress = 0.4;
    }
    dialogMovement(dialog().inside);
    expect(pictures()).toHaveLength(0);
    expect(played.at(-1)?.frames[0]).toEqual({ opacity: 0.6 });
  });

  test("uxq_5_2_its_picture_is_scrolled_as_it_was", () => {
    const shown = dialog();
    const text = shown.inside.nextElementSibling as HTMLElement;
    const scrolled: number[] = [];
    Element.prototype.scrollTo = function (...given: unknown[]) {
      scrolled.push(Number(given[1]));
    };
    const movement = dialogMovement(shown.inside);
    text.scrollTop = 120;
    text.dispatchEvent(new Event("scroll"));
    movement.destroy();
    expect(scrolled).toEqual([120]);
    Reflect.deleteProperty(Element.prototype, "scrollTo");
  });

  test("uxq_5_2_a_part_of_no_dialog_moves_nothing", () => {
    dialogMovement(drawn("<p></p>")).destroy();
    expect(played).toEqual([]);
  });
});

describe("the items of a list (UXQ-5.1, UXQ-5.2)", () => {
  /** A list of the items `keys`, each 40 px high, the first at the top. */
  function list(...keys: string[]): HTMLElement {
    const element = drawn("<ul></ul>");
    placed(element, 10, 100);
    for (const key of keys) {
      const item = document.createElement("li");
      item.dataset["key"] = key;
      element.append(item);
    }
    arrange(element);
    return element;
  }

  /** Gives each item of `element` its place, by its order. */
  function arrange(element: HTMLElement): void {
    element.querySelectorAll(":scope > [data-key]").forEach((item, index) => {
      placed(item, 10, 100 + index * 40);
    });
  }

  test("uxq_5_1_one_that_leaves_fades_and_the_others_slide_to_their_place", () => {
    const element = list("a", "b", "c");
    const movement = new ListMovement();
    movement.keep(element);
    element.querySelector('[data-key="a"]')?.remove();
    arrange(element);
    movement.move(element);
    expect(played.map((each) => each.frames[0])).toEqual([
      { transform: "translate(0px, 40px)" },
      { transform: "translate(0px, 40px)" },
      { opacity: 1 },
    ]);
    const ghost = element.querySelector<HTMLElement>("[data-leaving]");
    expect(ghost?.style.insetBlockStart).toBe("0px");
    expect(ghost?.style.position).toBe("absolute");
    played.at(-1)?.animation.dispatchEvent(new Event("finish"));
    expect(element.querySelector("[data-leaving]")).toBeNull();
  });

  test("uxq_5_1_one_that_enters_fades_in_and_one_that_stays_does_not_move", () => {
    const element = list("a");
    const movement = new ListMovement();
    movement.keep(element);
    const item = document.createElement("li");
    item.dataset["key"] = "b";
    element.append(item);
    arrange(element);
    movement.move(element);
    expect(played.map((each) => [each.element, each.frames])).toEqual([
      [item, [{ opacity: 0 }, { opacity: 1 }]],
    ]);
  });

  test("uxq_5_2_a_change_in_the_middle_of_another_starts_from_where_each_item_is", () => {
    const element = list("a", "b");
    const movement = new ListMovement();
    const [first, second] = [...element.children];
    const moving = first?.animate([], {}) as unknown as FakeAnimation;
    movement.keep(element);
    first?.before(second ?? "");
    arrange(element);
    movement.move(element);
    expect(moving.isCanceled).toBe(true);
    expect(played.slice(1).map((each) => each.frames[0])).toEqual([
      { transform: "translate(0px, 40px)" },
      { transform: "translate(0px, -40px)" },
    ]);
  });

  test("prf_3_26_what_moves_in_a_list_is_asked_for_once_and_what_moves_inside_an_item_goes_on", () => {
    const element = list("a", "b", "c");
    const inside = document.createElement("i");
    element.firstElementChild?.append(inside);
    const mark = inside.animate([], {}) as unknown as FakeAnimation;
    const asked = vi.spyOn(Element.prototype, "getAnimations");
    const movement = new ListMovement();
    movement.keep(element);
    movement.move(element);
    expect(asked).toHaveBeenCalledTimes(1);
    expect(mark.isCanceled).toBe(false);
  });

  test("uxq_5_1_the_first_items_of_a_list_and_a_list_out_of_the_page_do_not_move", () => {
    const movement = new ListMovement();
    const element = list();
    movement.keep(element);
    movement.move(element);
    movement.keep(null);
    movement.move(null);
    movement.move(element);
    expect(played).toEqual([]);
  });
});

describe("an offer (UXQ-5.1, NAV-21.17)", () => {
  /** The start and the end of a movement in. */
  const ENTER = { duration: MOVE_DURATION, easing: EASING_ENTER };

  test("uxq_5_1_it_rises_16_px_and_grows_with_its_opacity_and_goes_the_same_way_back", () => {
    const offer = drawn("<div>offer</div>");
    const { destroy } = riseMovement(offer);
    const start = { opacity: 0, transform: "translateY(16px) scale(0.96)" };
    const end = { opacity: 1, transform: "translateY(0px) scale(1)" };
    expect(played[0]?.frames).toEqual([start, end]);
    expect(played[0]?.options).toEqual({ duration: OPEN_DURATION, easing: EASING_ENTER });
    if (played[0] !== undefined) {
      played[0].animation.progress = null;
    }
    destroy();
    expect(played[1]?.frames).toEqual([end, start]);
    expect(played[1]?.options).toEqual({ duration: TOUCH_DURATION, easing: EASING_EXIT });
  });

  test("uxq_5_1_its_light_fades_in_and_its_icon_turns_half_a_turn_once", () => {
    lightMovement(drawn("<span></span>"));
    turnMovement(drawn("<span></span>"), "1 change");
    expect(played.map(({ frames }) => frames)).toEqual([
      [{ opacity: 0 }, { opacity: 1 }],
      [{ transform: "rotate(-180deg)" }, { transform: "none" }],
    ]);
    expect(played.map(({ options }) => options)).toEqual([ENTER, ENTER]);
  });

  test("uxq_5_1_another_count_moves_its_words_and_turns_the_icon_once_more", () => {
    const words = wordsMovement(drawn("<p></p>"), "1 change");
    const icon = turnMovement(drawn("<span></span>"), "1 change");
    expect(played).toHaveLength(1);
    words.update("2 changes");
    icon.update("2 changes");
    expect(played).toHaveLength(3);
    expect(played[1]?.frames).toEqual([
      { opacity: 0, transform: "translateY(6px)" },
      { opacity: 1, transform: "none" },
    ]);
    expect(played[1]?.options).toEqual(ENTER);
  });
});
