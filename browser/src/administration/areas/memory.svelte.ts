/**
 * What Administration keeps in its memory while it is open, and nowhere else (NAV-15.6, NAV-16.1):
 * the people whose names it knows, and the person whose activity the area Activity shows. The
 * address stays `/admin/activity`, so a reload shows everyone.
 */
import type { ServerCalls } from "../../server_client/calls/index";
import { KnownPeople } from "../people/known.svelte";
import type { NamedPerson } from "../people/person";

/** The memory of Administration. */
export class AdministrationMemory {
  /** The people whose names are known. */
  readonly people: KnownPeople;
  /** The person whose activity is shown; everyone when none. */
  person: NamedPerson | undefined = $state();

  /** The memory of a screen that reads through `calls`. */
  constructor(calls: ServerCalls) {
    this.people = new KnownPeople(calls);
  }
}
