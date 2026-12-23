/** Tests of the records of the browser and of the reading of its heap, on invented values. */
import { expect, test } from "vitest";

import { memoryOf } from "./heap";
import { measuredLine, memoryRecord, publishedRecords, recordVerdict } from "./records";
import { SCREENS } from "./screens";

/** A heap of an object of 40 bytes, compiled code of 100, a text of 7 and 500 of the inspector. */
const HEAP = JSON.stringify({
  snapshot: {
    meta: {
      node_fields: ["type", "name", "id", "self_size"],
      node_types: [["object", "code", "string", "native"], "string", "number", "number"],
    },
  },
  nodes: [0, 0, 1, 40, 1, 0, 3, 100, 2, 0, 5, 7, 3, 1, 7, 500],
  strings: ["Invented", "blink::NetworkResourcesData::ResourceData"],
});

test("uxq_6_2_the_memory_held_is_without_the_compiled_code_and_the_whole_is_with_it", () => {
  expect(memoryOf(HEAP)).toEqual({ whole: 147, held: 47 });
  expect(() => memoryOf(HEAP.replace("self_size", "size"))).toThrow(/without its types/);
});

test("uxq_6_2_prf_8_3_a_whole_memory_more_than_15_percent_above_its_record_fails", () => {
  const records = { "memory.home": 1_000 };
  expect(recordVerdict("memory.home", 1_150, records)).toEqual({
    line: "ok memory.home: 1150 bytes, record 1000 bytes",
    passes: true,
  });
  expect(recordVerdict("memory.home", 1_151, records).passes).toBe(false);
  expect(recordVerdict("memory.trash", 1, records).line).toMatch(/^FAIL .* no record$/);
});

test("prf_8_1_each_screen_that_is_walked_has_a_record_of_its_own", () => {
  const walked = SCREENS.filter((screen) => screen.reach === undefined);
  const names = walked.map((screen) => memoryRecord(screen.name));
  expect(names).toContain("memory.home_a_search");
  expect(new Set(names).size).toBe(walked.length);
  const published = Object.keys(publishedRecords()).filter((name) => name.startsWith("memory."));
  expect(published.filter((name) => !names.includes(name))).toEqual([]);
  expect(measuredLine("memory.home", 12)).toBe("memory.home 12.000 bytes runs 12.000");
});
