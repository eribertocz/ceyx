/**
 * The installation values (CON-43.1): `GET /installation`, read before a session, with no header
 * of CON-29.1 and no other of the API, answered by `ceyx.installation`.
 */
import type { TypedContract } from "../../contracts/index";
import type { Ports } from "../ports";
import { outcomeOf } from "../request";
import { type Called, type Expected, calledOf } from "./answer";
import { OK } from "./statuses";

/** The path of the installation values, outside `/api` (CON-27.3). */
export const INSTALLATION_PATH = "/installation";

/**
 * The greatest size of a `ceyx.installation` read, in bytes. CON-43 states no limit; every
 * document its schema accepts is far smaller.
 */
const INSTALLATION_BYTES = 65_536;

/** A `ceyx.installation` read from an answer. */
export type InstallationDocument = Extract<
  TypedContract,
  { contract: "ceyx.installation" }
>["value"];

/** What `GET /installation` answers. */
const INSTALLATION: Expected<InstallationDocument> = {
  contract: "ceyx.installation",
  bytes: INSTALLATION_BYTES,
  pick: (typed) => (typed.contract === "ceyx.installation" ? typed.value : undefined),
};

/**
 * Reads the installation values through `ports`: one `GET /installation`, without
 * `Ceyx-Request` or `Ceyx-Contract-Version`, since it is no route of `/api` (CON-29.2).
 */
export async function readInstallation(
  ports: Ports,
  signal?: AbortSignal,
): Promise<Called<InstallationDocument>> {
  let response: Response;
  try {
    response = await ports.fetch(INSTALLATION_PATH, {
      method: "GET",
      ...(signal === undefined ? {} : { signal }),
    });
  } catch {
    return signal?.aborted === true ? { kind: "stopped" } : { kind: "unreachable" };
  }
  return calledOf(await outcomeOf(response), INSTALLATION, OK);
}
