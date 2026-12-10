//! The check `dependency-graph` of the server (ENG-2.1, ENG-2.2) and the unsafe-code lint of
//! every crate (ENG-3.1).
//!
//! It reads `architecture/order.toml`, the tables of 8.5 and 8.6 of
//! `spec/architecture/architecture.md` and the graph of the workspace given by `cargo metadata`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The prefix of every crate of the workspace.
const CRATE_PREFIX: &str = "ceyx-";

/// One row of the order: the number, the name and the title of a module.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Module {
    number: i64,
    name: String,
    title: String,
}

/// The order of the modules and its further limits (`architecture/order.toml`).
#[derive(Debug, Clone)]
struct Order {
    server: Vec<Module>,
    browser: Vec<Module>,
    server_doors_independent: Vec<String>,
    server_only: Vec<String>,
    browser_only: Vec<String>,
    composition_root: String,
}

/// The arrows between the crates of the workspace, by module name.
type Graph = BTreeMap<String, BTreeSet<String>>;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_text(relative: &str) -> Result<String, String> {
    let path = workspace_root().join(relative);
    std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))
}

fn read_toml(relative: &str) -> Result<toml::Table, String> {
    read_text(relative)?
        .parse::<toml::Table>()
        .map_err(|error| format!("{relative}: {error}"))
}

fn string_field(value: &toml::Value, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("order.toml: missing text `{key}`"))
}

fn modules_of(table: &toml::Table, side: &str) -> Result<Vec<Module>, String> {
    let rows = table
        .get(side)
        .and_then(|section| section.get("modules"))
        .and_then(toml::Value::as_array)
        .ok_or_else(|| format!("order.toml: missing [{side}] modules"))?;
    rows.iter()
        .map(|row| {
            Ok(Module {
                number: row
                    .get("number")
                    .and_then(toml::Value::as_integer)
                    .ok_or("order.toml: missing `number`")?,
                name: string_field(row, "name")?,
                title: string_field(row, "title")?,
            })
        })
        .collect()
}

fn read_order() -> Result<Order, String> {
    let table = read_toml("architecture/order.toml")?;
    let limits = table
        .get("limits")
        .ok_or("order.toml: missing [limits]")?
        .clone();
    let doors = limits
        .get("server_doors_independent")
        .and_then(toml::Value::as_array)
        .ok_or("order.toml: missing `server_doors_independent`")?
        .iter()
        .map(|door| {
            door.as_str()
                .map(str::to_owned)
                .ok_or("order.toml: a door is not text")
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Order {
        server: modules_of(&table, "server")?,
        browser: modules_of(&table, "browser")?,
        server_doors_independent: doors,
        server_only: vec![
            string_field(&limits, "server_only_accipiter")?,
            string_field(&limits, "server_only_storage")?,
        ],
        browser_only: vec![string_field(&limits, "browser_only_server")?],
        composition_root: string_field(&limits, "composition_root")?,
    })
}

/// The rows (number and title) of the table under the heading that starts with `heading`.
fn table_rows(document: &str, heading: &str) -> Result<Vec<(i64, String)>, String> {
    let mut lines = document
        .lines()
        .skip_while(|line| !line.starts_with(heading));
    if lines.next().is_none() {
        return Err(format!("architecture.md: no section `{heading}`"));
    }
    let mut rows = Vec::new();
    for line in lines.take_while(|line| !line.starts_with("## ")) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if let [_, number, title, ..] = cells.as_slice()
            && let Ok(number) = number.parse::<i64>()
        {
            rows.push((number, (*title).to_owned()));
        }
    }
    Ok(rows)
}

/// The differences between the order and the tables of 8.5 and 8.6 (ENG-2.2).
fn order_differences(order: &Order, document: &str) -> Result<Vec<String>, String> {
    let mut differences = Vec::new();
    for (side, modules, heading) in [
        ("server", &order.server, "## 8.5 "),
        ("browser", &order.browser, "## 8.6 "),
    ] {
        let expected = table_rows(document, heading)?;
        let actual: Vec<(i64, String)> = modules
            .iter()
            .map(|module| (module.number, module.title.clone()))
            .collect();
        let rows = expected.len().max(actual.len());
        for row in 0..rows {
            let (in_order, in_table) = (actual.get(row), expected.get(row));
            if in_order != in_table {
                differences.push(format!(
                    "[{side}] row {}: order.toml {in_order:?}, {}: {in_table:?}",
                    row + 1,
                    heading.trim()
                ));
            }
        }
    }
    Ok(differences)
}

/// The crates of the workspace and their arrows to other crates of the workspace.
fn read_graph() -> Result<Graph, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(workspace_root())
        .output()
        .map_err(|error| format!("cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("cargo metadata: {error}"))?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or("cargo metadata: no packages")?;
    let mut graph = Graph::new();
    for package in packages {
        let name = package["name"]
            .as_str()
            .ok_or("cargo metadata: a package has no name")?;
        let arrows = package["dependencies"]
            .as_array()
            .ok_or("cargo metadata: no dependencies")?
            .iter()
            .filter(|dependency| dependency["path"].is_string())
            .filter_map(|dependency| dependency["name"].as_str())
            .map(module_name)
            .collect();
        graph.insert(module_name(name), arrows);
    }
    Ok(graph)
}

/// The module of a crate: `ceyx-activity-log` is `activity_log`.
fn module_name(crate_name: &str) -> String {
    crate_name
        .strip_prefix(CRATE_PREFIX)
        .unwrap_or(crate_name)
        .replace('-', "_")
}

/// The violations of the order and of its further limits in the graph of the server (ENG-2.1).
fn graph_violations(order: &Order, graph: &Graph) -> Vec<String> {
    let numbers: BTreeMap<&str, i64> = order
        .server
        .iter()
        .map(|module| (module.name.as_str(), module.number))
        .collect();
    let root = order.composition_root.as_str();
    let mut violations = Vec::new();
    for (from, arrows) in graph {
        if arrows.contains(root) {
            violations.push(format!("`{from}` uses the composition root `{root}`"));
        }
        if from == root {
            violations.extend(
                arrows
                    .iter()
                    .filter(|to| to.as_str() != root && !numbers.contains_key(to.as_str()))
                    .map(|to| format!("crate `{to}` has no number")),
            );
            continue;
        }
        let Some(from_number) = numbers.get(from.as_str()) else {
            violations.push(format!("crate `{from}` has no number"));
            continue;
        };
        for to in arrows.iter().filter(|to| to.as_str() != root) {
            match numbers.get(to.as_str()) {
                None => violations.push(format!("crate `{to}` has no number")),
                Some(to_number) if to_number >= from_number => violations.push(format!(
                    "`{from}` ({from_number}) uses `{to}` ({to_number}), not a lower number"
                )),
                Some(_) => {}
            }
            if order.server_doors_independent.contains(from)
                && order.server_doors_independent.contains(to)
            {
                violations.push(format!("door `{from}` uses door `{to}`"));
            }
        }
    }
    violations.extend(cycles(graph));
    violations.extend(limit_names(order));
    violations
}

/// The modules named by the limits that are missing from their table.
fn limit_names(order: &Order) -> Vec<String> {
    let known =
        |modules: &[Module], name: &String| modules.iter().any(|module| &module.name == name);
    let server = order
        .server_doors_independent
        .iter()
        .chain(&order.server_only)
        .filter(|name| !known(&order.server, name));
    let browser = order
        .browser_only
        .iter()
        .filter(|name| !known(&order.browser, name));
    server
        .chain(browser)
        .map(|name| format!("limit names unknown module `{name}`"))
        .collect()
}

/// One message per module that lies on a cycle of the graph.
fn cycles(graph: &Graph) -> Vec<String> {
    graph
        .keys()
        .filter(|start| reaches(graph, start, start, &mut BTreeSet::new()))
        .map(|start| format!("cycle through `{start}`"))
        .collect()
}

fn reaches(graph: &Graph, from: &str, target: &str, seen: &mut BTreeSet<String>) -> bool {
    graph.get(from).is_some_and(|arrows| {
        arrows
            .iter()
            .any(|to| to == target || (seen.insert(to.clone()) && reaches(graph, to, target, seen)))
    })
}

fn report(problems: &[String]) -> Result<(), String> {
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

fn sample_order() -> Order {
    let module = |number, name: &str| Module {
        number,
        name: name.to_owned(),
        title: name.to_owned(),
    };
    Order {
        server: vec![
            module(1, "contracts"),
            module(13, "storage"),
            module(33, "web_door"),
            module(35, "commands"),
        ],
        browser: vec![module(5, "server_client")],
        server_doors_independent: vec!["web_door".to_owned(), "commands".to_owned()],
        server_only: vec!["storage".to_owned()],
        browser_only: vec!["server_client".to_owned()],
        composition_root: "ceyx".to_owned(),
    }
}

fn sample_graph(arrows: &[(&str, &str)]) -> Graph {
    let mut graph = Graph::new();
    for name in ["contracts", "storage", "web_door", "commands", "ceyx"] {
        graph.insert(name.to_owned(), BTreeSet::new());
    }
    for (from, to) in arrows {
        graph
            .entry((*from).to_owned())
            .or_default()
            .insert((*to).to_owned());
    }
    graph
}

#[test]
fn eng_2_1_every_arrow_of_the_workspace_points_to_a_lower_number() -> Result<(), String> {
    report(&graph_violations(&read_order()?, &read_graph()?))
}

#[test]
fn eng_2_1_a_lower_arrow_passes() {
    let graph = sample_graph(&[("storage", "contracts"), ("commands", "storage")]);
    assert!(graph_violations(&sample_order(), &graph).is_empty());
}

#[test]
fn eng_2_1_an_arrow_to_an_equal_or_higher_number_fails() {
    let graph = sample_graph(&[("contracts", "storage"), ("storage", "storage")]);
    let violations = graph_violations(&sample_order(), &graph);
    assert!(
        violations
            .iter()
            .any(|v| v.starts_with("`contracts` (1) uses `storage`"))
    );
    assert!(
        violations
            .iter()
            .any(|v| v.starts_with("`storage` (13) uses `storage`"))
    );
}

#[test]
fn eng_2_1_a_cycle_fails() {
    let graph = sample_graph(&[("contracts", "storage"), ("storage", "contracts")]);
    let violations = graph_violations(&sample_order(), &graph);
    assert!(violations.contains(&"cycle through `contracts`".to_owned()));
}

#[test]
fn eng_2_1_a_crate_with_no_number_fails() {
    let graph = sample_graph(&[("unnumbered", "contracts"), ("commands", "other")]);
    let violations = graph_violations(&sample_order(), &graph);
    assert!(violations.contains(&"crate `unnumbered` has no number".to_owned()));
    assert!(violations.contains(&"crate `other` has no number".to_owned()));
}

#[test]
fn eng_2_1_a_door_that_uses_another_door_fails() {
    let graph = sample_graph(&[("commands", "web_door")]);
    let violations = graph_violations(&sample_order(), &graph);
    assert_eq!(violations, vec!["door `commands` uses door `web_door`"]);
}

#[test]
fn eng_2_1_the_composition_root_may_use_every_module() {
    let graph = sample_graph(&[
        ("ceyx", "contracts"),
        ("ceyx", "storage"),
        ("ceyx", "web_door"),
        ("ceyx", "commands"),
    ]);
    assert!(graph_violations(&sample_order(), &graph).is_empty());
}

#[test]
fn eng_2_1_a_crate_that_uses_the_composition_root_fails() {
    let graph = sample_graph(&[("commands", "ceyx"), ("ceyx", "unnumbered")]);
    let violations = graph_violations(&sample_order(), &graph);
    assert_eq!(
        violations,
        vec![
            "crate `unnumbered` has no number",
            "`commands` uses the composition root `ceyx`",
        ]
    );
}

#[test]
fn eng_2_1_a_limit_that_names_an_unknown_module_fails() {
    let mut order = sample_order();
    order.server_only.push("unknown".to_owned());
    order.browser_only.push("storage".to_owned());
    let violations = graph_violations(&order, &sample_graph(&[]));
    assert_eq!(
        violations,
        vec![
            "limit names unknown module `unknown`",
            "limit names unknown module `storage`",
        ]
    );
}

#[test]
fn eng_2_2_the_order_equals_the_tables_of_the_architecture() -> Result<(), String> {
    let document = read_text("spec/architecture/architecture.md")?;
    report(&order_differences(&read_order()?, &document)?)
}

#[test]
fn eng_2_2_a_row_that_differs_fails() -> Result<(), String> {
    let document = read_text("spec/architecture/architecture.md")?;
    let mut order = read_order()?;
    if let Some(row) = order.server.get_mut(4) {
        row.title = "Texts".to_owned();
    }
    if let Some(row) = order.browser.get_mut(0) {
        row.number = 0;
    }
    assert_eq!(order_differences(&order, &document)?.len(), 2);
    Ok(())
}

#[test]
fn eng_3_1_every_crate_forbids_unsafe_code() -> Result<(), String> {
    let workspace = read_toml("Cargo.toml")?;
    let level = workspace
        .get("workspace")
        .and_then(|table| table.get("lints"))
        .and_then(|lints| lints.get("rust"))
        .and_then(|rust| rust.get("unsafe_code"))
        .and_then(toml::Value::as_str);
    let mut problems = Vec::new();
    if level != Some("forbid") {
        problems.push(format!(
            "workspace lint unsafe_code is {level:?}, not forbid"
        ));
    }
    for module in read_graph()?.keys() {
        let manifest = read_toml(&format!("crates/{module}/Cargo.toml"))?;
        let inherits = manifest
            .get("lints")
            .and_then(|lints| lints.get("workspace"))
            .and_then(toml::Value::as_bool);
        if inherits != Some(true) {
            problems.push(format!(
                "crate `{module}` does not inherit the workspace lints"
            ));
        }
    }
    report(&problems)
}
