/**
 * Dashboard (8.6, number 16): opens a dashboard, asks for its visible panels, keeps it coherent.
 *
 * It gives the form of what it asks of the server, by [`DashboardPorts`]: an opening, the calls of
 * its panels and their cancellation (CON-9, CON-32). Each answer is of one opening: one
 * publication, one "today" and one time zone (PRI-10).
 */

import type { CallEvent, TypedContract } from "../contracts/index";
import type { Called } from "../server_client/calls/index";

/** The document of the contract `Name`. */
type DocumentOf<Name extends TypedContract["contract"]> = Extract<
  TypedContract,
  { readonly contract: Name }
>["value"];

/** An opening of a dashboard (`ceyx.opening`). */
export type Opening = DocumentOf<"ceyx.opening">;
/** What is asked in one call (`ceyx.panel_request`). */
export type PanelRequest = DocumentOf<"ceyx.panel_request">;
/** What a reader has set (`ceyx.view_state`). */
export type ViewState = DocumentOf<"ceyx.view_state">;

/** The dashboard to open. */
export interface OpenRequest {
  /** The dashboard. */
  readonly dashboard: Opening["dashboard"];
  /** Its version; the published one when it is absent. */
  readonly version?: Opening["version"];
  /** The view asked; the author's when it is absent. */
  readonly view?: ViewState;
  /** The screen it is opened on, which decides the conditions of its panels. */
  readonly screen: PanelRequest["screen"];
  /** The past moment asked; the current one when it is absent. */
  readonly as_of?: NonNullable<ViewState["as_of"]>;
}

/** A call in course. */
export interface PanelCall {
  /** Closes the call: the server drops what it still asks (CON-9.5). */
  close(): void;
  /** Cancels the ask `ask` of the call; its answer may still come (CON-9.5). */
  cancel(ask: string): void;
}

/** How a call ended before its first frame: anything but its answer. */
export type CallRefusal = Exclude<Called<never>, { readonly kind: "document" }>;

/** What a dashboard asks of the server, which the Shell gives from the Server client. */
export interface DashboardPorts {
  /** Opens a dashboard (CON-9.10); `signal` stops waiting for it. */
  open(request: OpenRequest, signal: AbortSignal): Promise<Called<Opening>>;
  /** Closes the opening `open`. */
  close(open: Opening["open"]): void;
  /**
   * Sends `request`: `take` receives what the call says, in its order, and `refused` why it was
   * refused whole.
   */
  ask(
    request: PanelRequest,
    take: (event: CallEvent) => void,
    refused: (refusal: CallRefusal) => void,
  ): PanelCall;
}
