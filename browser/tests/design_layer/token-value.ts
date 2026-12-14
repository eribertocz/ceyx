/** The value of a token of the tokens document, for the tests of the design layer. */

import { isToken, type Token, type TokenTree } from "../../src/design_layer/tokens/document";

/** The value of `node` when it is a token that holds a value, not an alias or a group. */
export function tokenValue<Value>(
  node: Token<Value> | TokenTree<Value> | undefined,
): Value | undefined {
  if (node === undefined || !isToken(node)) {
    return undefined;
  }
  const value = node.$value;
  return typeof value === "string" ? undefined : value;
}
