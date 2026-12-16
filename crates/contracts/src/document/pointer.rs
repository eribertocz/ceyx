//! The place of a value in a document, as a JSON Pointer (RFC 6901, CON-1.19).

use std::fmt::Write as _;

/// One step of a pointer: a property name or a list index.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Step {
    /// A property of an object, by its exact name.
    Property(String),
    /// An item of a list, by its index.
    Index(usize),
}

/// A JSON Pointer (RFC 6901), built only from the root by appending steps.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct JsonPointer {
    /// The text of the pointer: `""` for the root.
    text: String,
    /// The steps from the root, in order.
    steps: Vec<Step>,
}

impl JsonPointer {
    /// The pointer to the whole document: the empty string.
    ///
    /// ```
    /// use ceyx_contracts::document::JsonPointer;
    ///
    /// assert_eq!(JsonPointer::root().as_str(), "");
    /// ```
    #[must_use]
    pub const fn root() -> Self {
        Self {
            text: String::new(),
            steps: Vec::new(),
        }
    }

    /// The pointer to the property `name` of the object this pointer names. The name is
    /// escaped as RFC 6901 says: `~` as `~0`, then `/` as `~1`.
    ///
    /// ```
    /// use ceyx_contracts::document::JsonPointer;
    ///
    /// assert_eq!(JsonPointer::root().property("a/b~c").as_str(), "/a~1b~0c");
    /// ```
    #[must_use]
    pub fn property(&self, name: &str) -> Self {
        let mut text = self.text.clone();
        text.push('/');
        text.push_str(&name.replace('~', "~0").replace('/', "~1"));
        self.with_step(text, Step::Property(name.to_owned()))
    }

    /// The pointer to the item `index` of the list this pointer names.
    ///
    /// ```
    /// use ceyx_contracts::document::JsonPointer;
    ///
    /// assert_eq!(JsonPointer::root().property("panels").index(2).as_str(), "/panels/2");
    /// ```
    #[must_use]
    pub fn index(&self, index: usize) -> Self {
        let mut text = self.text.clone();
        // Writing to a `String` cannot fail.
        let _ = write!(text, "/{index}");
        self.with_step(text, Step::Index(index))
    }

    /// The text of the pointer.
    ///
    /// ```
    /// use ceyx_contracts::document::JsonPointer;
    ///
    /// assert_eq!(JsonPointer::root().property("title").as_str(), "/title");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The steps from the root, in order.
    pub(super) fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// Whether this pointer is `ancestor` or a place inside it.
    pub(super) fn is_within(&self, ancestor: &Self) -> bool {
        self.steps.starts_with(&ancestor.steps)
    }

    /// This pointer with one more step, whose text is already `text`.
    fn with_step(&self, text: String, step: Step) -> Self {
        let mut steps = self.steps.clone();
        steps.push(step);
        Self { text, steps }
    }
}
