//! The XML reader of the S3 client (STO-4.18, technology 9.3.2): written here, for the answer
//! of `ListObjectsV2` only. It bounds size and depth, and refuses a document type, a
//! processing instruction after the declaration, a comment, CDATA and any entity but the five
//! predefined ones and numeric character references. Every refusal is `CYX_STO_UNAVAILABLE`.

use ceyx_contracts::error::Failure;

use super::failures::unavailable;

/// The largest document, in bytes.
pub(super) const LARGEST_DOCUMENT: usize = 4 * 1024 * 1024;

/// The deepest element, counting the root as 1.
const DEEPEST_LEVEL: usize = 8;

/// The opening of the XML declaration.
const DECLARATION_START: &str = "<?xml";

/// The end of the XML declaration.
const DECLARATION_END: &str = "?>";

/// The bytes that end a name.
const NAME_ENDS: &[char] = &['/', '>', '=', '<', '"', '\'', '&', '!', '?'];

/// What the reader meets, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum XmlEvent {
    /// The start of an element, by its name.
    Start(String),
    /// The end of the last element started.
    End,
    /// Text inside an element, its references replaced.
    Text(String),
}

/// The events of `document`.
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when `document` is not one well-formed element within the bounds of
/// the reader.
pub(super) fn read_events(document: &[u8]) -> Result<Vec<XmlEvent>, Failure> {
    if document.len() > LARGEST_DOCUMENT {
        return Err(unavailable());
    }
    let text = std::str::from_utf8(document).map_err(|_| unavailable())?;
    let mut reader = Reader {
        rest: skip_declaration(text)?,
        open: Vec::new(),
        root_read: false,
        events: Vec::new(),
    };
    while reader.step()? {}
    if reader.open.is_empty() && reader.root_read {
        Ok(reader.events)
    } else {
        Err(unavailable())
    }
}

/// `text` after its XML declaration, when it starts with one.
fn skip_declaration(text: &str) -> Result<&str, Failure> {
    let Some(after) = text.strip_prefix(DECLARATION_START) else {
        return Ok(text);
    };
    if !after.starts_with(|next: char| next.is_ascii_whitespace()) {
        return Err(unavailable());
    }
    let end = after.find(DECLARATION_END).ok_or_else(unavailable)?;
    Ok(&after[end + DECLARATION_END.len()..])
}

/// The state of a reading.
struct Reader<'a> {
    /// What is left to read.
    rest: &'a str,
    /// The names of the elements open, outermost first.
    open: Vec<String>,
    /// Whether the root element was read.
    root_read: bool,
    /// The events met.
    events: Vec<XmlEvent>,
}

impl<'a> Reader<'a> {
    /// Reads the text up to the next markup and that markup; `false` at the end.
    fn step(&mut self) -> Result<bool, Failure> {
        let next = self.rest.find('<').unwrap_or(self.rest.len());
        let text = &self.rest[..next];
        self.rest = &self.rest[next..];
        if self.open.is_empty() {
            if !text
                .trim_matches(|character: char| character.is_ascii_whitespace())
                .is_empty()
            {
                return Err(unavailable());
            }
        } else if !text.is_empty() {
            self.events.push(XmlEvent::Text(decoded(text)?));
        }
        if self.rest.is_empty() {
            return Ok(false);
        }
        if self.rest.starts_with("<!") || self.rest.starts_with("<?") {
            return Err(unavailable());
        }
        if let Some(after) = self.rest.strip_prefix("</") {
            self.end_tag(after)?;
        } else {
            self.start_tag()?;
        }
        Ok(true)
    }

    /// Reads an end tag, `after` being the text after `</`.
    fn end_tag(&mut self, after: &'a str) -> Result<(), Failure> {
        let (name, after) = name_at(after)?;
        let after = after.trim_start_matches(|character: char| character.is_ascii_whitespace());
        let after = after.strip_prefix('>').ok_or_else(unavailable)?;
        if self.open.pop().as_deref() != Some(name) {
            return Err(unavailable());
        }
        self.rest = after;
        self.events.push(XmlEvent::End);
        Ok(())
    }

    /// Reads a start tag or an empty-element tag, with its attributes.
    fn start_tag(&mut self) -> Result<(), Failure> {
        let (name, mut after) = name_at(&self.rest[1..])?;
        if (self.open.is_empty() && self.root_read) || self.open.len() >= DEEPEST_LEVEL {
            return Err(unavailable());
        }
        let empty = loop {
            after = after.trim_start_matches(|character: char| character.is_ascii_whitespace());
            if let Some(rest) = after.strip_prefix("/>") {
                after = rest;
                break true;
            }
            if let Some(rest) = after.strip_prefix('>') {
                after = rest;
                break false;
            }
            after = attribute(after)?;
        };
        self.root_read = true;
        self.events.push(XmlEvent::Start(name.to_owned()));
        if empty {
            self.events.push(XmlEvent::End);
        } else {
            self.open.push(name.to_owned());
        }
        self.rest = after;
        Ok(())
    }
}

/// The name at the start of `text`, and the text after it.
fn name_at(text: &str) -> Result<(&str, &str), Failure> {
    let end = text
        .find(|character: char| character.is_ascii_whitespace() || NAME_ENDS.contains(&character))
        .unwrap_or(text.len());
    if end == 0 {
        return Err(unavailable());
    }
    Ok((&text[..end], &text[end..]))
}

/// The text after the attribute at the start of `text`: `name = "value"` or `name = 'value'`.
/// Its value is checked and dropped.
fn attribute(text: &str) -> Result<&str, Failure> {
    let (_, after) = name_at(text)?;
    let after = after.trim_start_matches(|character: char| character.is_ascii_whitespace());
    let after = after.strip_prefix('=').ok_or_else(unavailable)?;
    let after = after.trim_start_matches(|character: char| character.is_ascii_whitespace());
    let quote = after
        .chars()
        .next()
        .filter(|quote| matches!(quote, '"' | '\''));
    let quote = quote.ok_or_else(unavailable)?;
    let value_and_rest = &after[1..];
    let end = value_and_rest.find(quote).ok_or_else(unavailable)?;
    let value = &value_and_rest[..end];
    if value.contains('<') {
        return Err(unavailable());
    }
    decoded(value)?;
    Ok(&value_and_rest[end + 1..])
}

/// `text` with each reference replaced by its character.
fn decoded(text: &str) -> Result<String, Failure> {
    let mut written = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        written.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let end = after.find(';').ok_or_else(unavailable)?;
        written.push(referenced(&after[..end])?);
        rest = &after[end + 1..];
    }
    written.push_str(rest);
    Ok(written)
}

/// The character of the reference `&name;`.
fn referenced(name: &str) -> Result<char, Failure> {
    let code = match name {
        "lt" => return Ok('<'),
        "gt" => return Ok('>'),
        "amp" => return Ok('&'),
        "apos" => return Ok('\''),
        "quot" => return Ok('"'),
        _ => match name.strip_prefix("#x") {
            Some(hexadecimal) => number(hexadecimal, 16),
            None => name
                .strip_prefix('#')
                .and_then(|decimal| number(decimal, 10)),
        },
    };
    code.and_then(char::from_u32)
        .filter(|character| *character != '\0')
        .ok_or_else(unavailable)
}

/// The number `digits` in `radix`: at least one digit, and nothing else.
fn number(digits: &str, radix: u32) -> Option<u32> {
    let only_digits = !digits.is_empty() && digits.chars().all(|digit| digit.is_digit(radix));
    only_digits
        .then(|| u32::from_str_radix(digits, radix).ok())
        .flatten()
}
