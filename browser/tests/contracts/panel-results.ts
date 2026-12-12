/**
 * Documents of `ceyx.panel_result` for the tests of the check of values against columns
 * (CON-1.27), written from the examples of `contracts/examples/ceyx.panel_result/`, and their
 * reading.
 */

import { expect } from "vitest";

import { canonicalBytes, documentLimits, parseContractVersion, readContract, readDocument, writeContract } from "../../src/contracts/index";

/** The receipts of the examples. */
const RECEIPTS =
  '[{"role":"values","receipt":"eyJhbGciOiJFZERTQSIsImtpZCI6ImFjYy0yMDI2LTExIn0.eyJjb250cmFjdCI6ImFjY2lwaXRlci5yZWNlaXB0In0.c2lnbmF0dXJlLW9mLXRoZS1leGFtcGxl","id":"0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b","from_cache":false}]';

/** The outcome of reading a document: its canonical text written again, or its findings as (code, place). */
export type Outcome =
  | { readonly ok: true; readonly written: string }
  | { readonly ok: false; readonly findings: readonly (readonly [string, string])[]; readonly omitted: number };

/**
 * The column at `position` of `type`, nullable when `nullable`, with the parameters `parameters`
 * (JSON members, without braces).
 */
export function column(position: number, type: string, nullable: boolean, parameters = ""): string {
  const extra = parameters === "" ? "" : `,${parameters}`;
  return `{"name":"c${position}","item":{"place":"values","position":${position}},"type":"${type}","nullable":${nullable}${extra},"label":"Column ${position}"}`;
}

/** A `ready` answer of the part `values` with `columns` and `rows`, and the members `extra` (JSON, with a leading comma). */
export function valuesDocument(columns: readonly string[], rows: string, extra = ""): string {
  return (
    '{"contract":"ceyx.panel_result","contract_version":"1.0.0","ask":"a1","panel":"p_sales_trend",' +
    `"part":"values","sequence":3,"state":"ready","columns":[${columns.join(",")}],"rows":${rows},` +
    `"receipts":${RECEIPTS},"data_as_of":"2026-11-28T05:40:00Z","confidence":"verifiable","notices":[],` +
    `"timing":{"ceyx_ms":12,"waited_ms":240}${extra}}`
  );
}

/** A `ready` answer of the part `members` with `columns` and `members`. */
export function membersDocument(columns: readonly string[], members: string): string {
  return (
    '{"contract":"ceyx.panel_result","contract_version":"1.0.0","ask":"a2","filter":"f_region",' +
    `"part":"members","sequence":1,"state":"ready","columns":[${columns.join(",")}],"rows":[],` +
    `"receipts":${RECEIPTS.replace('"values"', '"members"')},"confidence":"not_reproducible",` +
    `"notices":["live_tables"],"more":{"remain":false},"members":${members},"timing":{"ceyx_ms":4,"waited_ms":31}}`
  );
}

/** A `then` holding `rows`, paired with the first row. */
export function thenWith(rows: string): string {
  return (
    `,"then":{"status":"paired","rows":${rows},"receipts":${RECEIPTS},"confidence":"verifiable",` +
    '"notices":[],"publication":"pub_2026_11_01","pairs":[{"now":0,"then":0,"status":"both"}]}'
  );
}

/** Reads `text` strictly as `ceyx.panel_result`, with its schema and the check of its values. */
export function readPanelResultText(text: string): Outcome {
  const version = parseContractVersion("1.0.0");
  const limits = documentLimits(5_000_000, 32);
  if (version === undefined || limits === undefined) {
    throw new Error("invalid test setup");
  }
  const read = readDocument(new TextEncoder().encode(text), "ceyx.panel_result", [version], limits, () => true);
  if (!read.ok) {
    throw new Error(`strict reading without a schema refused the document: ${JSON.stringify(read.findings.items)}`);
  }
  const typed = readContract(read.document);
  if (typed === undefined) {
    throw new Error("no generated reader for ceyx.panel_result");
  }
  if (!typed.ok) {
    const findings = typed.findings.items.map((finding) => [finding.code, finding.place.text] as const);
    return { ok: false, findings, omitted: typed.findings.omitted };
  }
  const written = new TextDecoder().decode(canonicalBytes(writeContract(typed.value)));
  expect(written).toBe(new TextDecoder().decode(canonicalBytes(read.document.tree)));
  return { ok: true, written };
}

/** The findings of `text`, as (code, place); none when it is accepted. */
export function findingsOf(text: string): readonly (readonly [string, string])[] {
  const outcome = readPanelResultText(text);
  return outcome.ok ? [] : outcome.findings;
}

/** `CYX_CON_VALUE_INVALID` at each of `places`. */
export function invalidAt(...places: readonly string[]): readonly (readonly [string, string])[] {
  return places.map((place) => ["CYX_CON_VALUE_INVALID", place] as const);
}

/**
 * The findings of a document with the one column `columnJson` and one row per value of
 * `values` (JSON texts).
 */
export function cellFindings(columnJson: string, values: readonly string[]): readonly (readonly [string, string])[] {
  return findingsOf(valuesDocument([columnJson], `[${values.map((value) => `[${value}]`).join(",")}]`));
}
