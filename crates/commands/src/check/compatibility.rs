//! The versions this Ceyx was tested with (CIN-5.1): `compatibility.json`, at the root of the
//! repository, built into the executable.

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object,
};

/// The file.
const FILE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../compatibility.json"
));

/// The versions of Accipiter a Ceyx was tested with (CIN-5.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AccipiterVersions {
    /// The lowest.
    lowest: String,
    /// The highest.
    highest: String,
}

/// Whether this Ceyx was tested with the version `version` of Accipiter (CIN-5.1), as `ceyx check` and
/// Health say it (ADM-4.1, ADM-3.12).
///
/// ```
/// use ceyx_commands::is_accipiter_supported;
///
/// assert!(!is_accipiter_supported("0.0.0"));
/// ```
#[must_use]
pub fn is_accipiter_supported(version: &str) -> bool {
    AccipiterVersions::tested().is_some_and(|tested| tested.hold(version))
}

impl AccipiterVersions {
    /// Those of this Ceyx; `None` when the file built into the executable does not say them.
    pub(crate) fn tested() -> Option<Self> {
        Self::of(FILE)
    }

    /// Those of `file`, the text of a `compatibility.json`.
    fn of(file: &str) -> Option<Self> {
        let limits = DocumentLimits {
            bytes: MaxDocumentBytes::new(u64::try_from(file.len()).ok()?)?,
            depth: MaxDepth::new(4)?,
        };
        let document = read_json_object(file.as_bytes(), limits).ok()?;
        let versions = member(&document, "accipiter")?;
        let version = |name: &str| match member(versions, name)? {
            Node::Text(version) => Some(version.clone()),
            _ => None,
        };
        Some(Self {
            lowest: version("lowest")?,
            highest: version("highest")?,
        })
    }

    /// Whether `version`, `MAJOR.MINOR.PATCH`, is inside: its major and minor numbers are not under
    /// those of the lowest nor over those of the highest. A patch changes no contract.
    pub(crate) fn hold(&self, version: &str) -> bool {
        match (line(&self.lowest), line(version), line(&self.highest)) {
            (Some(lowest), Some(version), Some(highest)) => (lowest..=highest).contains(&version),
            _ => false,
        }
    }

    /// The lowest and the highest version tested: what is accepted (ADM-2.3).
    pub(crate) fn accepted(&self) -> Vec<String> {
        vec![self.lowest.clone(), self.highest.clone()]
    }
}

/// The major and the minor number of `version`.
fn line(version: &str) -> Option<(u64, u64)> {
    let mut numbers = version.split('.').map(str::parse);
    match (numbers.next(), numbers.next()) {
        (Some(Ok(major)), Some(Ok(minor))) => Some((major, minor)),
        _ => None,
    }
}

/// The member `name` of the object `node`.
fn member<'node>(node: &'node Node, name: &str) -> Option<&'node Node> {
    let Node::Object(members) = node else {
        return None;
    };
    let mut members = members.iter();
    members.find_map(|(found, value)| (found == name).then_some(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text of a file whose versions of Accipiter are `lowest` and `highest`.
    fn versions(lowest: &str, highest: &str) -> AccipiterVersions {
        let text =
            format!(r#"{{"accipiter":{{"lowest":"{lowest}","highest":"{highest}"}},"other":[]}}"#);
        AccipiterVersions::of(&text).unwrap()
    }

    #[test]
    fn cin_5_1_a_version_is_inside_by_its_major_and_minor_numbers() {
        let tested = versions("0.8.1", "0.10.0");
        for inside in ["0.8.0", "0.8.9", "0.9.0", "0.10.0", "0.10.7"] {
            assert!(tested.hold(inside), "{inside}");
        }
        for outside in ["0.7.9", "0.11.0", "1.9.0", "0", "0.x.0", ""] {
            assert!(!tested.hold(outside), "{outside}");
        }
        assert_eq!(tested.accepted(), ["0.8.1", "0.10.0"]);
    }

    #[test]
    fn cin_5_1_a_file_without_the_versions_of_accipiter_says_none() {
        for text in [
            "",
            "[]",
            "{}",
            r#"{"accipiter":1}"#,
            r#"{"accipiter":{"lowest":1}}"#,
        ] {
            assert_eq!(AccipiterVersions::of(text), None, "{text}");
        }
    }

    #[test]
    fn cin_5_1_rdm_4_4_the_file_is_of_this_version_and_tested_from_0_9_0() {
        let limits = DocumentLimits {
            bytes: MaxDocumentBytes::new(65_536).unwrap(),
            depth: MaxDepth::new(4).unwrap(),
        };
        let document = read_json_object(FILE.as_bytes(), limits).unwrap();
        let Node::Object(members) = &document else {
            panic!("an object");
        };
        let names: Vec<&str> = members.iter().map(|(name, _)| name.as_str()).collect();
        let expected = [
            "ceyx",
            "accipiter",
            "identity_providers",
            "object_stores",
            "browsers",
            "screen_readers",
            "unicode",
        ];
        assert_eq!(names, expected);
        let text = |text: &str| Node::Text(text.to_owned());
        let is = |name: &str, value: &str| member(&document, name) == Some(&text(value));
        assert!(is("ceyx", env!("CARGO_PKG_VERSION")));
        assert!(is("unicode", ceyx_text::UNICODE_VERSION));
        let tested = AccipiterVersions::tested().unwrap();
        assert!(tested.hold("0.9.0"));
        assert!(!tested.hold("0.8.9"));
        for list in [
            "identity_providers",
            "object_stores",
            "browsers",
            "screen_readers",
        ] {
            let Some(Node::List(items)) = member(&document, list) else {
                panic!("{list}");
            };
            let names: Vec<&Node> = items.iter().filter_map(|it| member(it, "name")).collect();
            assert_eq!(names.len(), items.len(), "{list}");
            let is_sorted = names.is_sorted_by(|first, second| match (first, second) {
                (Node::Text(first), Node::Text(second)) => first < second,
                _ => false,
            });
            assert!(is_sorted, "{list}");
        }
    }
}
