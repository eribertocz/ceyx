//! The names of the model as Menura writes them (Menura E0D-1).

/// A name between double quotes, its own ones doubled: what stands between them is compared exactly,
/// so nothing in a name is ever read as something else.
fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// The parts of `reference`, `dataset.field` or `metric`, each as it is written: a dot between double
/// quotes separates nothing.
fn parts(reference: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut is_quoted = false;
    for (place, byte) in reference.bytes().enumerate() {
        match byte {
            b'"' => is_quoted = !is_quoted,
            b'.' if !is_quoted => {
                parts.push(&reference[start..place]);
                start = place + 1;
            }
            _ => {}
        }
    }
    parts.push(&reference[start..]);
    parts
}

/// The name a part written between double quotes has, or `None` for one without them.
fn delimited(part: &str) -> Option<String> {
    let inside = part.strip_prefix('"')?.strip_suffix('"')?;
    Some(inside.replace("\"\"", "\""))
}

/// `reference` with every name quoted (CON-3.7). A name without quotes is the same in any case, and
/// Menura keeps it in upper case (E0D-1.1).
pub(crate) fn quoted_reference(reference: &str) -> String {
    let quote = |part| {
        let name = delimited(part).unwrap_or_else(|| part.to_ascii_uppercase());
        quoted(&name)
    };
    let quoted: Vec<String> = parts(reference).into_iter().map(quote).collect();
    quoted.join(".")
}

/// The dataset of `reference`, as it is written.
pub(crate) fn dataset_of(reference: &str) -> Option<&str> {
    match parts(reference)[..] {
        [dataset, _] => Some(dataset),
        _ => None,
    }
}

/// The name of the output that shows `reference`: its last part, without its quotes (Menura
/// E1-5.1).
pub(crate) fn output_of(reference: &str) -> String {
    let last = parts(reference).pop().unwrap_or(reference);
    delimited(last).unwrap_or_else(|| last.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{dataset_of, output_of, quoted_reference};

    #[test]
    fn con_3_7_every_name_is_quoted_and_a_dot_or_a_quote_in_it_stays_in_it() {
        let cases = [
            (
                "stores.region",
                "\"STORES\".\"REGION\"",
                Some("stores"),
                "region",
            ),
            ("NET_SALES", "\"NET_SALES\"", None, "NET_SALES"),
            (
                "\"Order.Lines\".\"a\"\"b\"",
                "\"Order.Lines\".\"a\"\"b\"",
                Some("\"Order.Lines\""),
                "a\"b",
            ),
            (
                "sales.x\" OR 1=1",
                "\"SALES\".\"X\"\" OR 1=1\"",
                Some("sales"),
                "x\" OR 1=1",
            ),
        ];
        for (reference, quoted, dataset, output) in cases {
            assert_eq!(quoted_reference(reference), quoted);
            assert_eq!(dataset_of(reference), dataset);
            assert_eq!(output_of(reference), output);
        }
    }
}
