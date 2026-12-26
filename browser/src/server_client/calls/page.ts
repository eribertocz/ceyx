/**
 * A page of a list (CON-64): `ceyx.page`, whose `items` are each a whole document of the contract
 * the route lists, read strictly as that contract (CON-1.26), and `after` when more remain.
 */
import {
  type ContractName,
  type ContractVersion,
  type TypedContract,
  parseContractVersion,
  readContract,
  readInside,
} from "../../contracts/index";
import type { Outcome } from "../request";
import { type Called, type Expected, calledOf } from "./answer";
import { OK } from "./statuses";
import { ITEMS_AT_ONCE, Turns } from "./turns";

/** The greatest size of a page, in bytes: 16 MiB (CON-64.6). */
export const PAGE_BYTES = 16_777_216;

/** The versions of the items the browser application reads. */
const ITEM_VERSIONS: readonly ContractVersion[] = ["1.0.0"].flatMap(
  (text) => parseContractVersion(text) ?? [],
);

/** A `ceyx.page` read from an answer. */
type PageDocument = Extract<TypedContract, { contract: "ceyx.page" }>["value"];

/** A page of a list: its items, read as their contract, and the cursor of the next page. */
export interface Page<T> {
  /** The items, in the order of the answer. */
  readonly items: readonly T[];
  /** The cursor of the next page (CON-31.2); absent on the last page. */
  readonly after?: string;
}

/** What a page holds: the contract of its items and their typed value. */
export interface PageItems<T> {
  /** The contract of every item. */
  readonly contract: ContractName;
  /** The typed value of `typed`, when it is the contract of the items. */
  readonly pick: (typed: TypedContract) => T | undefined;
}

/** What a route of a list answers: `ceyx.page`. */
const PAGE: Expected<PageDocument> = {
  contract: "ceyx.page",
  bytes: PAGE_BYTES,
  pick: (typed) => (typed.contract === "ceyx.page" ? typed.value : undefined),
};

/** The item `item` of a page read as `items`, or `undefined` when it is not that contract. */
function itemOf<T>(item: PageDocument["items"][number], items: PageItems<T>): T | undefined {
  // The page was read strictly with all it holds, so an item is not parsed again.
  const document = readInside(item.asRead, items.contract, ITEM_VERSIONS);
  const reading = document === undefined ? undefined : readContract(document);
  return reading?.ok === true ? items.pick(reading.value) : undefined;
}

/** Each item of `page` read as `items`, a few in each of `turns`, or `undefined` when one is not. */
async function itemsOf<T>(
  page: PageDocument,
  items: PageItems<T>,
  turns: Turns,
): Promise<readonly T[] | undefined> {
  const read: T[] = [];
  for (const [index, item] of page.items.entries()) {
    if (index > 0 && index % ITEMS_AT_ONCE === 0) {
      await turns.giveWay();
    }
    const value = itemOf(item, items);
    if (value === undefined) {
      return undefined;
    }
    read.push(value);
  }
  return read;
}

/**
 * The page answered in `outcome`, with status 200, its items read as `items`; unreadable when the
 * answer or one of its items is not what the route lists.
 */
export async function pageOf<T>(outcome: Outcome, items: PageItems<T>): Promise<Called<Page<T>>> {
  const turns = new Turns();
  const called = await calledOf(outcome, PAGE, OK, turns);
  if (called.kind !== "document") {
    return called;
  }
  const read = await itemsOf(called.value, items, turns);
  await turns.still();
  if (read === undefined) {
    return { kind: "unreadable", status: OK };
  }
  const after = called.value.after;
  return {
    kind: "document",
    value: after === undefined ? { items: read } : { items: read, after },
  };
}
