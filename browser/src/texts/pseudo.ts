/**
 * The pseudo-language of the tests of kinds 9 to 11 (TST-2.3), made from the English catalog:
 * every letter that has an accented form takes it, and the literal text of every message, and of
 * every case of its `plural` and `select`, grows by 40 % of its characters, rounded up, with
 * accented vowels at its end. Placeholders, cases and `#` stay as they are, and the plural rules
 * are those of English.
 */
import { type Catalog, type TextKey, type Texts, catalogOf, textKeys } from "./catalog";
import { type Message, type MessagePart, parseMessage } from "./message";

const ACCENTED: Readonly<Record<string, string>> = {
  a: "á",
  e: "é",
  i: "í",
  o: "ó",
  u: "ú",
  n: "ñ",
  c: "ç",
  y: "ý",
  A: "Á",
  E: "É",
  I: "Í",
  O: "Ó",
  U: "Ú",
  N: "Ñ",
  C: "Ç",
  Y: "Ý",
};

const FILLER = "áéíóú";

const GROWTH = 0.4;

/** The catalog of the pseudo-language. */
export function pseudoCatalog(): Catalog {
  const english = catalogOf("en").texts;
  const texts: Partial<Record<TextKey, string>> = {};
  for (const key of textKeys()) {
    texts[key] = pseudoText(english[key]);
  }
  return { pluralLanguage: "en", texts: { ...english, ...texts } satisfies Texts };
}

/** The pseudo-language form of one English text; a text not of the subset stays as it is. */
export function pseudoText(text: string): string {
  const parsed = parseMessage(text);
  return parsed.ok ? writeMessage(parsed.message) : text;
}

/** Writes `message` back in the subset, in the pseudo-language. */
function writeMessage(message: Message): string {
  let literalLength = 0;
  let written = "";
  for (const part of message) {
    if (part.kind === "literal") {
      literalLength += part.text.length;
    }
    written += writePart(part);
  }
  return written + filler(Math.ceil(literalLength * GROWTH));
}

/** Writes one part in the pseudo-language. */
function writePart(part: MessagePart): string {
  switch (part.kind) {
    case "literal":
      return [...part.text].map((character) => ACCENTED[character] ?? character).join("");
    case "count":
      return "#";
    case "argument":
      return `{${part.name}}`;
    case "plural":
    case "select": {
      const cases = [...part.cases].map(([name, inner]) => ` ${name} {${writeMessage(inner)}}`);
      return `{${part.name}, ${part.kind},${cases.join("")}}`;
    }
  }
}

/** `length` accented vowels. */
function filler(length: number): string {
  let text = "";
  for (let index = 0; index < length; index += 1) {
    text += FILLER[index % FILLER.length] ?? "";
  }
  return text;
}
