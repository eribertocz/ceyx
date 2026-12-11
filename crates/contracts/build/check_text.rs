//! Finds a property name repeated in one object of a schema's text, which `serde_json` would
//! silently read as its last value: a schema file that repeats a name fails the build
//! (CON-1.26), as a document that does is not JSON (CON-1.2).

use super::child;

/// One open object or list of the text, from the root.
enum Frame {
    /// An object: its names so far, the name of the value being read, and whether a name
    /// comes next.
    Object {
        /// The names so far.
        names: Vec<String>,
        /// The name of the value being read.
        current: String,
        /// Whether the next string is a name.
        awaiting_name: bool,
    },
    /// A list: the index of the item being read.
    List(usize),
}

/// The JSON Pointer of the first property name of `text` repeated in its object, or `None`.
/// `text` is valid JSON.
pub fn repeated_name(text: &str) -> Option<String> {
    let mut frames: Vec<Frame> = Vec::new();
    let mut characters = text.char_indices();
    while let Some((start, character)) = characters.next() {
        match character {
            '{' => frames.push(Frame::Object {
                names: Vec::new(),
                current: String::new(),
                awaiting_name: true,
            }),
            '[' => frames.push(Frame::List(0)),
            '}' | ']' => {
                frames.pop();
            }
            ',' => match frames.last_mut() {
                Some(Frame::Object { awaiting_name, .. }) => *awaiting_name = true,
                Some(Frame::List(index)) => *index += 1,
                None => {}
            },
            ':' => {
                if let Some(Frame::Object { awaiting_name, .. }) = frames.last_mut() {
                    *awaiting_name = false;
                }
            }
            '"' => {
                let end = string_end(&mut characters)?;
                let raw = text.get(start..end)?;
                if let Some(pointer) = read_name(&mut frames, raw) {
                    return Some(pointer);
                }
            }
            _ => {}
        }
    }
    None
}

/// The byte just after the closing quote of the string whose opening quote was just read.
fn string_end(characters: &mut std::str::CharIndices<'_>) -> Option<usize> {
    let mut escaped = false;
    for (index, character) in characters.by_ref() {
        match (escaped, character) {
            (true, _) => escaped = false,
            (false, '\\') => escaped = true,
            (false, '"') => return Some(index + 1),
            _ => {}
        }
    }
    None
}

/// Takes the string `raw`, with its quotes, as the next name of the innermost object when a
/// name comes next; answers the pointer of the name when the object already has it.
fn read_name(frames: &mut [Frame], raw: &str) -> Option<String> {
    let (
        Frame::Object {
            names,
            current,
            awaiting_name: true,
        },
        outer,
    ) = frames.split_last_mut()?
    else {
        return None;
    };
    let name: String = serde_json::from_str(raw).ok()?;
    if names.contains(&name) {
        return Some(child(&pointer_of(outer), &name));
    }
    names.push(name.clone());
    *current = name;
    None
}

/// The JSON Pointer of the value being read inside `frames`.
fn pointer_of(frames: &[Frame]) -> String {
    frames
        .iter()
        .fold(String::new(), |pointer, frame| match frame {
            Frame::Object { current, .. } => child(&pointer, current),
            Frame::List(index) => child(&pointer, &index.to_string()),
        })
}
