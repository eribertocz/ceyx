// A long answer is read in turns (PRF-3.26, UXQ-1.3): between two of them the page does what waits,
// so that no press is behind the read of a page of 200 items (CON-64.2). The turns are counted, so
// the same answer always takes the same ones (ENG-4.1).
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import type { Ports } from "../../../src/server_client";
import { ServerCalls } from "../../../src/server_client/calls/index";
import { ITEMS_AT_ONCE } from "../../../src/server_client/calls/turns";
import { Library, folder } from "../../administration/library";

/** The most items of a page (CON-64.2). */
const LONGEST_PAGE = 200;

/** The calls to a library of `count` folders. */
function callsOf(count: number): ServerCalls {
  const folders = Array.from({ length: count }, (_, number) =>
    folder(`f_${String(number)}`, `Folder ${String(number)}`, ["view"]),
  );
  const library = new Library(folders);
  const ports: Ports = {
    fetch: (url, init) => library.fetch(url, init),
    now: () => 0,
    random: () => 0,
    wait: () => Promise.resolve(),
  };
  return new ServerCalls(ports);
}

/** Reads the first page of `count` folders: how many it has, and how often the page had its turn. */
async function readPage(count: number): Promise<{ items: number; gaveWay: number }> {
  let gaveWay = 0;
  vi.stubGlobal("scheduler", {
    yield: () => {
      gaveWay += 1;
      return Promise.resolve();
    },
  });
  const called = await callsOf(count).library().folders({ limit: LONGEST_PAGE }, "act");
  return { items: called.kind === "document" ? called.value.items.length : 0, gaveWay };
}

/** What the person does on the page: its presses. */
let events = new EventTarget();

beforeEach(() => {
  events = new EventTarget();
  vi.stubGlobal("window", { addEventListener: events.addEventListener.bind(events) });
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("the reading of a long answer (PRF-3.26)", () => {
  test("prf_3_26_a_page_of_200_items_gives_way_before_its_checks_and_every_few_items", async () => {
    const betweenItems = LONGEST_PAGE / ITEMS_AT_ONCE - 1;
    expect(await readPage(LONGEST_PAGE)).toEqual({
      items: LONGEST_PAGE,
      gaveWay: 2 + betweenItems,
    });
  });

  /** The turns of a page of 200 items that wait for a paint while something moves. */
  const PAINTS = 2 + LONGEST_PAGE / ITEMS_AT_ONCE - 1;

  /** A page on which something moves until `endTime`, and which hears `events`. */
  function moving(
    endTime: number,
    visibilityState = "visible",
    events = new EventTarget(),
    finished = new Promise<void>(() => undefined),
  ) {
    const effect = { getComputedTiming: () => ({ endTime }) };
    const animation = { playState: "running", effect, finished };
    return {
      visibilityState,
      getAnimations: () => [animation],
      addEventListener: events.addEventListener.bind(events),
      removeEventListener: events.removeEventListener.bind(events),
    };
  }

  /** Counts the paints asked for, each of which does `paint`. */
  function countPaints(paint: (draw: () => void) => void): () => number {
    let paints = 0;
    vi.stubGlobal("requestAnimationFrame", (draw: () => void) => {
      paints += 1;
      paint(draw);
    });
    return () => paints;
  }

  test("uxq_5_2_an_answer_that_arrives_during_a_movement_is_read_when_it_ends", async () => {
    let end = (): void => undefined;
    const finished = new Promise<void>((resolve) => {
      end = resolve;
    });
    const page = moving(200, "visible", new EventTarget(), finished);
    vi.stubGlobal("document", page);
    countPaints((draw) => {
      draw();
    });
    const read = vi.fn<() => void>();
    const reading = callsOf(3).library().folders({ limit: 3 }, "act").then(read);
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(read).not.toHaveBeenCalled();
    page.getAnimations = () => [];
    end();
    await reading;
    expect(read).toHaveBeenCalledOnce();
  });

  test("uxq_5_2_it_waits_250_ms_at_most_and_a_press_ends_the_wait", async () => {
    vi.stubGlobal("document", moving(1_000));
    countPaints((draw) => {
      draw();
    });
    const start = performance.now();
    await callsOf(3).library().folders({ limit: 3 }, "act");
    const waited = performance.now() - start;
    expect(waited).toBeGreaterThan(150);
    const pressed = callsOf(3).library().folders({ limit: 3 }, "act");
    setTimeout(() => events.dispatchEvent(new Event("pointerdown")), 20);
    const again = performance.now();
    await pressed;
    expect(performance.now() - again).toBeLessThan(150);
  });

  test("uxq_5_3_while_something_moves_each_turn_waits_for_a_paint", async () => {
    vi.stubGlobal("document", moving(200));
    const paints = countPaints((draw) => {
      draw();
    });
    expect(await readPage(LONGEST_PAGE)).toEqual({ items: LONGEST_PAGE, gaveWay: 0 });
    expect(paints()).toBe(PAINTS);
  });

  test("uxq_5_3_a_mark_of_waiting_is_no_movement_to_wait_for", async () => {
    vi.stubGlobal("document", moving(Infinity));
    const paints = countPaints((draw) => {
      draw();
    });
    expect(await readPage(LONGEST_PAGE)).toEqual({ items: LONGEST_PAGE, gaveWay: PAINTS });
    expect(paints()).toBe(0);
  });

  test("prf_3_26_a_page_nobody_sees_is_read_without_a_paint", async () => {
    vi.stubGlobal("document", moving(200, "hidden"));
    const paints = countPaints(() => undefined);
    expect(await readPage(LONGEST_PAGE)).toEqual({ items: LONGEST_PAGE, gaveWay: PAINTS });
    expect(paints()).toBe(0);
  });

  test("prf_3_26_a_page_hidden_while_it_waits_for_a_paint_goes_on", async () => {
    const events = new EventTarget();
    const page = moving(200, "visible", events);
    vi.stubGlobal("document", page);
    const paints = countPaints(() => {
      page.visibilityState = "hidden";
      events.dispatchEvent(new Event("visibilitychange"));
    });
    const read = await readPage(LONGEST_PAGE);
    expect(read).toEqual({ items: LONGEST_PAGE, gaveWay: PAINTS - 1 });
    expect(paints()).toBe(1);
  });

  test("prf_3_26_a_short_answer_is_read_at_once", async () => {
    expect(await readPage(3)).toEqual({ items: 3, gaveWay: 0 });
  });

  test("prf_3_26_a_browser_without_a_scheduler_does_what_waits_between_two_turns", async () => {
    vi.stubGlobal("scheduler", undefined);
    let isRead = false;
    const reading = callsOf(LONGEST_PAGE)
      .library()
      .folders({ limit: LONGEST_PAGE }, "act")
      .then((called) => {
        isRead = true;
        return called;
      });
    let turns = 0;
    while (!isRead) {
      await new Promise((resolve) => setTimeout(resolve));
      turns += 1;
    }
    expect((await reading).kind).toBe("document");
    expect(turns).toBeGreaterThan(LONGEST_PAGE / ITEMS_AT_ONCE);
  });
});
