//! A route: a method, the pattern of its paths and the version it comes in (CON-26.5,
//! CON-26.7).

use ceyx_contracts::error::Failure;

use crate::version::ReleaseVersion;

/// The methods of the routes of CON-27 and CON-28.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HttpMethod {
    /// `GET`.
    Get,
    /// `POST`.
    Post,
    /// `PATCH`.
    Patch,
    /// `DELETE`.
    Delete,
}

impl HttpMethod {
    /// The method whose text is exactly `text`, if it is one of the four.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "GET" => Some(Self::Get),
            "POST" => Some(Self::Post),
            "PATCH" => Some(Self::Patch),
            "DELETE" => Some(Self::Delete),
            _ => None,
        }
    }

    /// The text of the method.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }
}

/// The last segment of a pattern that matches one or more segments.
const REST: &str = "…";

/// One segment of a pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PatternSegment {
    /// Matches exactly this text.
    Literal(&'static str),
    /// `{name}`: matches any one non-empty segment.
    Placeholder,
    /// `…`, last: matches one or more non-empty segments.
    Rest,
}

impl PatternSegment {
    /// The segment written `text`, or `None` when it is outside the form of a pattern.
    fn parse(text: &'static str) -> Option<Self> {
        if text == REST {
            return Some(Self::Rest);
        }
        if let Some(name) = text
            .strip_prefix('{')
            .and_then(|rest| rest.strip_suffix('}'))
        {
            let is_name = !name.is_empty()
                && name
                    .chars()
                    .all(|character| character.is_ascii_lowercase() || character == '_');
            return is_name.then_some(Self::Placeholder);
        }
        let is_literal = !text.is_empty() && !text.contains(['{', '}', '…', '?']);
        is_literal.then_some(Self::Literal(text))
    }
}

/// The pattern of the paths of a route, as CON-27 writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathPattern {
    /// The pattern as written.
    text: &'static str,
    /// Its segments after the first `/`; none for the pattern `/`.
    segments: Vec<PatternSegment>,
}

impl PathPattern {
    /// The pattern written `text`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when `text` does not start with `/`, has an empty segment, a `…` that
    /// is not last, or a segment that is neither a literal, `{name}` (a name of `a`–`z` and
    /// `_`) nor `…`.
    pub fn parse(text: &'static str) -> Result<Self, Failure> {
        let rest = text.strip_prefix('/').ok_or_else(Failure::internal)?;
        if rest.is_empty() {
            return Ok(Self {
                text,
                segments: Vec::new(),
            });
        }
        let segments = rest
            .split('/')
            .map(PatternSegment::parse)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(Failure::internal)?;
        let rest_before_last = segments
            .iter()
            .rev()
            .skip(1)
            .any(|segment| *segment == PatternSegment::Rest);
        if rest_before_last {
            return Err(Failure::internal());
        }
        Ok(Self { text, segments })
    }

    /// The pattern as written.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.text
    }

    /// Whether the path segments `path` (after the first `/`) match the pattern.
    pub(crate) fn matches(&self, path: &[&str]) -> bool {
        let mut remaining = path;
        for segment in &self.segments {
            let Some((first, after)) = remaining.split_first() else {
                return false;
            };
            let matched = match segment {
                PatternSegment::Rest => return remaining.iter().all(|part| !part.is_empty()),
                PatternSegment::Literal(literal) => first == literal,
                PatternSegment::Placeholder => !first.is_empty(),
            };
            if !matched {
                return false;
            }
            remaining = after;
        }
        remaining.is_empty()
    }
}

/// A route of the binding: its method, its paths and the version it comes in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// The method.
    pub method: HttpMethod,
    /// The pattern of its paths.
    pub pattern: PathPattern,
    /// The version that brings it (CON-26.7).
    pub from: ReleaseVersion,
    /// Its method and path as CON-27 and CON-28 write them, the `route` of its metrics
    /// (ADM-6.11).
    label: &'static str,
}

impl Route {
    /// The route `method pattern_text`, from `from`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when `pattern_text` is not a pattern ([`PathPattern::parse`]).
    pub fn new(
        method: HttpMethod,
        pattern_text: &'static str,
        from: ReleaseVersion,
    ) -> Result<Self, Failure> {
        let pattern = PathPattern::parse(pattern_text)?;
        let label = format!("{} {pattern_text}", method.as_str()).leak();
        Ok(Self {
            method,
            pattern,
            from,
            label,
        })
    }

    /// Its method and path as CON-27 and CON-28 write them (`GET /api/v1/folders`), the
    /// `route` of its metrics (ADM-6.11). A table is made once, at start, so the text of each
    /// route lives as long as the server.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        self.label
    }
}
