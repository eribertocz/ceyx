"""Reading Rust source for the checks `unsafe` and `size`: code without its strings and comments."""
import re

RAW_STRING_START = re.compile(r"(?:b|c)?r(#*)\"")
CHARACTER_LITERAL = re.compile(r"'(?:\\[^']*|[^'\\\n])'")
IDENTIFIER_CHARACTER = re.compile(r"[A-Za-z0-9_]")


def blank(text):
    """Return `text` with every character but the line breaks replaced by a space."""
    return "".join("\n" if character == "\n" else " " for character in text)


def code_only(source):
    """Return `source` with every comment, string literal and character literal blanked.

    Line breaks are kept, so a line number in the result is a line number in the source.
    """
    pieces = []
    position = 0
    length = len(source)
    while position < length:
        end = literal_or_comment_end(source, position)
        if end is None:
            pieces.append(source[position])
            position += 1
        else:
            pieces.append(blank(source[position:end]))
            position = end
    return "".join(pieces)


def literal_or_comment_end(source, position):
    """Return where the comment or literal that starts at `position` ends, or None."""
    if source.startswith("//", position):
        line_end = source.find("\n", position)
        return len(source) if line_end == -1 else line_end
    if source.startswith("/*", position):
        return block_comment_end(source, position)
    starts_word = position == 0 or not IDENTIFIER_CHARACTER.match(source[position - 1])
    raw = RAW_STRING_START.match(source, position) if starts_word else None
    if raw:
        closing = '"' + raw.group(1)
        found = source.find(closing, raw.end())
        return len(source) if found == -1 else found + len(closing)
    if source[position] == '"':
        return string_end(source, position)
    if source[position] == "'":
        character = CHARACTER_LITERAL.match(source, position)
        return character.end() if character else None
    return None


def block_comment_end(source, position):
    """Return the end of the block comment at `position`; block comments nest in Rust."""
    depth = 0
    index = position
    while index < len(source):
        if source.startswith("/*", index):
            depth += 1
            index += 2
        elif source.startswith("*/", index):
            depth -= 1
            index += 2
            if depth == 0:
                return index
        else:
            index += 1
    return len(source)


def string_end(source, position):
    """Return the end of the string literal whose opening quote is at `position`."""
    index = position + 1
    while index < len(source):
        if source[index] == "\\":
            index += 2
        elif source[index] == '"':
            return index + 1
        else:
            index += 1
    return len(source)


def attributes(code):
    """Yield (line number, offset, text) of every attribute `#[...]` or `#![...]` of blanked code."""
    for match in re.finditer(r"#!?\[", code):
        depth = 0
        index = match.end() - 1
        while index < len(code):
            if code[index] == "[":
                depth += 1
            elif code[index] == "]":
                depth -= 1
                if depth == 0:
                    break
            index += 1
        line_number = code.count("\n", 0, match.start()) + 1
        yield line_number, match.start(), code[match.start() : index + 1]
