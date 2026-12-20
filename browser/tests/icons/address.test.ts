// The address of each icon (DSG-8.1) is written whole in `src/icons/names.ts`: one built from the
// name is read by the build from a list of the files taken when the module is first transformed,
// so that a page transformed before the icons are copied asks for no icon at all.
import { describe, expect, test } from "vitest";

import { ICON_NAMES, iconAddress } from "../../src/icons";
import { fileSystem } from "../contracts/node";

/** The source of the module that gives the addresses. */
async function namesSource(): Promise<string> {
  const files = await fileSystem();
  const address = new URL("../../src/icons/names.ts", import.meta.url);
  return new TextDecoder().decode(files.readFileSync(address));
}

describe("the address of an icon (DSG-8.1)", () => {
  test("dsg_8_1_every_address_is_written_whole_and_none_is_built_from_the_name", async () => {
    const source = await namesSource();
    expect(source).not.toMatch(/new URL\(`/);
    for (const name of ICON_NAMES) {
      expect(source).toContain(`new URL("./svg/${name}.svg", import.meta.url)`);
    }
  });

  test("dsg_8_1_each_icon_has_an_address_of_its_own", () => {
    const addresses = ICON_NAMES.map((name) => iconAddress(name));
    expect(new Set(addresses).size).toBe(ICON_NAMES.length);
    for (const address of addresses) {
      expect(address).not.toContain("undefined");
    }
  });
});
