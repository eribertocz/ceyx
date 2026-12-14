import { describe, expect, test } from "vitest";

import { TOKENS_DOCUMENT } from "../../src/design_layer";
import {
  changeScreen,
  screenChangeOf,
  screenTransitionStylesheet,
  type NamedElement,
  type TransitionDocument,
} from "../../src/router";

/** An element that records its `view-transition-name`. */
function element(): NamedElement & { readonly name: () => string } {
  const properties = new Map<string, string>();
  return {
    style: {
      setProperty: (property: string, value: string | null) => {
        properties.set(property, value ?? "");
      },
      removeProperty: (property: string) => {
        const value = properties.get(property) ?? "";
        properties.delete(property);
        return value;
      },
    },
    name: () => properties.get("view-transition-name") ?? "",
  };
}

/** A document with view transitions; `onStart` runs when one starts, before its update. */
function transitionDocument(onStart: () => void = () => undefined): TransitionDocument & {
  readonly started: () => number;
  readonly finish: () => Promise<void>;
} {
  let started = 0;
  let resolveFinished: () => void = () => undefined;
  const finished = new Promise<void>((resolve) => {
    resolveFinished = resolve;
  });
  return {
    startViewTransition(update: () => void) {
      started += 1;
      onStart();
      update();
      return { finished };
    },
    started: () => started,
    finish: async () => {
      resolveFinished();
      await finished;
      await Promise.resolve();
    },
  };
}

describe("transitions between screens (NAV-9)", () => {
  test("nav_9_1_with_view_transitions_and_full_motion_the_change_is_a_view_transition", () => {
    expect(screenChangeOf(transitionDocument(), "full")).toBe("view-transition");
  });

  test("nav_9_1_without_view_transitions_the_change_is_immediate", () => {
    expect(screenChangeOf({}, "full")).toBe("immediate");
    expect(screenChangeOf({}, "reduced")).toBe("immediate");
  });

  test("nav_9_2_with_reduced_motion_no_view_transition_starts", () => {
    const document = transitionDocument();
    expect(screenChangeOf(document, "reduced")).toBe("immediate");
    let updated = 0;
    changeScreen(document, "reduced", element(), () => {
      updated += 1;
      return element();
    });
    expect(updated).toBe(1);
    expect(document.started()).toBe(0);
  });

  test("nav_9_1_without_view_transitions_the_next_screen_is_drawn_at_once", () => {
    const actedOn = element();
    const next = element();
    let updated = 0;
    changeScreen({}, "full", actedOn, () => {
      updated += 1;
      return next;
    });
    expect(updated).toBe(1);
    expect(actedOn.name()).toBe("");
    expect(next.name()).toBe("");
  });

  test("nav_9_1_the_element_acted_on_grows_into_the_next_screen", async () => {
    const actedOn = element();
    const next = element();
    let nameOfTheActedOnBeforeTheUpdate = "";
    const document = transitionDocument(() => {
      nameOfTheActedOnBeforeTheUpdate = actedOn.name();
    });
    changeScreen(document, "full", actedOn, () => next);
    expect(document.started()).toBe(1);
    expect(nameOfTheActedOnBeforeTheUpdate).not.toBe("");
    expect(actedOn.name()).toBe("");
    expect(next.name()).toBe(nameOfTheActedOnBeforeTheUpdate);
    await document.finish();
    expect(next.name()).toBe("");
  });

  test("nav_9_1_without_an_element_acted_on_the_whole_screen_changes", () => {
    const document = transitionDocument();
    const next = element();
    changeScreen(document, "full", undefined, () => next);
    expect(document.started()).toBe(1);
    expect(next.name()).toBe("");
  });

  test("nav_9_2_the_durations_and_easing_of_a_transition_are_design_tokens", () => {
    expect(TOKENS_DOCUMENT.duration.move).toBeDefined();
    for (const part of ["group", "old", "new"]) {
      expect(screenTransitionStylesheet).toContain(`::view-transition-${part}(*)`);
    }
    expect(screenTransitionStylesheet).toContain("  animation-duration: var(--duration-move);\n");
    expect(screenTransitionStylesheet).toContain(
      "  animation-timing-function: var(--easing-move);\n",
    );
    expect(screenTransitionStylesheet).not.toMatch(/\d+m?s\b/);
  });
});
