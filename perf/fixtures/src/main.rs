//! `fixtures describe [<name>…]` prints one line of JSON for each fixture, or for those named:
//! what it holds, and the SHA-256 of every byte its answers have, by which two runs on two
//! platforms are compared (PRF-2.6). `fixtures compare <file>` makes every fixture and fails when
//! the SHA-256 of one is not the one of `<file>`, `perf/counts/fixtures.json`. `fixtures definition
//! <dashboard>` prints the definition of a dashboard, a document `ceyx.dashboard`.

use std::error::Error;
use std::process::ExitCode;

use aws_lc_rs::digest::{Context, SHA256};
use ceyx_perf_fixtures::dashboards::Dashboard;
use ceyx_perf_fixtures::{Built, Fixture, hexadecimal};
use serde_json::{Value, json};

/// How the program is asked.
const USAGE: &str = "usage: fixtures describe [<name>...] | fixtures compare <file> | \
                     fixtures definition <dashboard>";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("fixtures: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Does what `arguments` ask.
fn run(arguments: &[String]) -> Result<(), Box<dyn Error>> {
    let (command, names) = arguments.split_first().ok_or(USAGE)?;
    match command.as_str() {
        "describe" => {
            let fixtures = if names.is_empty() {
                Fixture::ALL.to_vec()
            } else {
                named(names)?
            };
            for fixture in fixtures {
                println!("{}", described(fixture)?);
            }
        }
        "compare" => {
            let [path] = names else {
                return Err(USAGE.into());
            };
            let committed: Value = serde_json::from_slice(&std::fs::read(path)?)?;
            compare(&Fixture::ALL, &committed)?;
        }
        "definition" => match named(names)?.as_slice() {
            [Fixture::DashboardA] => println!("{}", Dashboard::A.definition()),
            [Fixture::DashboardB] => println!("{}", Dashboard::B.definition()),
            _ => return Err(USAGE.into()),
        },
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

/// The fixtures `names`.
fn named(names: &[String]) -> Result<Vec<Fixture>, Box<dyn Error>> {
    names
        .iter()
        .map(|name| Fixture::from_name(name).ok_or_else(|| format!("no fixture {name}").into()))
        .collect()
}

/// Makes each of `fixtures` and prints whether its SHA-256 is the one `committed` has.
///
/// # Errors
///
/// When one differs, or `committed` has none for it.
fn compare(fixtures: &[Fixture], committed: &Value) -> Result<(), Box<dyn Error>> {
    let mut different = Vec::new();
    for fixture in fixtures {
        let (name, made) = (fixture.name(), &described(*fixture)?["sha256"]);
        if committed.get(name) == Some(made) {
            println!("ok    {name}");
        } else {
            println!("FAIL  {name}: {made}, committed {}", committed[name]);
            different.push(name);
        }
    }
    if different.is_empty() {
        Ok(())
    } else {
        Err(format!("PRF-2.6: other bytes than the committed ones: {different:?}").into())
    }
}

/// What `fixture` holds and the SHA-256 of its bytes: for each question its name, its query, its
/// columns, its rows as JSON when they are few enough, and its Arrow stream.
fn described(fixture: Fixture) -> Result<Value, Box<dyn Error>> {
    let questions = fixture.questions();
    let mut context = Context::new(&SHA256);
    let mut rows = 0;
    let mut most_rows = 0;
    for question in &questions {
        let built = Built::without_fingerprint(&question.columns, &*question.rows)?;
        rows += built.rows;
        most_rows = most_rows.max(built.rows);
        let texts = [
            question.name.as_str(),
            &question.key(),
            &built.columns,
            built.json_rows.as_deref().unwrap_or_default(),
        ];
        let parts = texts.iter().map(|text| text.as_bytes());
        for part in parts.chain([built.arrow.as_slice()]) {
            // Its length first, so that no two lists of parts have the same bytes.
            context.update(&(part.len() as u64).to_be_bytes());
            context.update(part);
        }
    }
    let digest = hexadecimal(context.finish().as_ref());
    let names: Vec<&str> = questions
        .iter()
        .map(|question| question.name.as_str())
        .collect();
    Ok(json!({
        "fixture": fixture.name(),
        "questions": questions.len(),
        "names": if names.len() <= 50 { json!(names) } else { Value::Null },
        "columns": questions.first().map_or(0, |question| question.columns.len()),
        "rows": rows,
        "most_rows": most_rows,
        "sha256": digest,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prf_2_6_eng_4_1_a_fixture_with_other_bytes_than_the_committed_ones_fails() {
        let fixtures = [Fixture::DashboardA];
        let made = described(Fixture::DashboardA).unwrap()["sha256"].clone();
        assert!(compare(&fixtures, &json!({ "dashboard_a": made })).is_ok());
        for committed in [json!({"dashboard_a": "00"}), json!({}), json!([])] {
            let failure = compare(&fixtures, &committed).unwrap_err().to_string();
            assert!(failure.starts_with("PRF-2.6: "), "{failure}");
        }
    }
}
