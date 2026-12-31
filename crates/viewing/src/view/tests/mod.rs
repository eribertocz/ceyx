//! The view state that applies to a version, its limits and the panels it shows (CON-8, CON-9.6).

use ceyx_contracts::document::{
    AcceptedValue, ContractName, ContractVersion, DocumentLimits, Identifier, JsonPointer,
    MaxDepth, MaxDocumentBytes, Node, read_document,
};
use ceyx_contracts::generated::{
    DashboardDocument, Identity, PanelRequestScreen, ViewStateDocument, read_dashboard,
    read_view_state, write_view_state,
};

use super::node::{integer, items, member, text};
use super::{ShownPanels, applied, check_view_limits};

/// The version the dashboards of the tests have.
const VERSION: &str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The contract `name` that `text` holds.
fn read(text: &str, name: ContractName) -> ceyx_contracts::document::ReadDocument {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(4 << 20).unwrap(),
        depth: MaxDepth::new(64).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    read_document(text.as_bytes(), name, &versions, limits, &|_| true).unwrap()
}

/// A dashboard of two tabs, with a choice, a filter `f_region` that has the members `region` and is
/// `more`, and a card shown only as `visible_when` says.
fn dashboard(region: &str, more: &str, visible_when: &str) -> DashboardDocument {
    let panel = |id: &str| {
        format!(
            r#"{{"contract":"ceyx.panel","contract_version":"1.0.0","data":{{"places":{{"value":[{{"metric":{{"reference":"amount_01"}}}}]}}}},"id":"{id}","title":"Panel","type":"kpi"}}"#
        )
    };
    let place = |panel: &str, more: &str| {
        format!(r#"{{"column":1,"columns":6,"panel":"{panel}","row":1,"rows":4{more}}}"#)
    };
    let (always, sometimes) = (panel("p_always"), panel("p_sometimes"));
    let first = place("p_always", "");
    let second = place(
        "p_sometimes",
        &format!(r#","visible_when":[{visible_when}]"#),
    );
    let text = format!(
        r#"{{"contract":"ceyx.dashboard","contract_version":"1.0.0","design_defaults":1,"id":"d_sales","language":"en","name":"Sales","structure":[{{"tab":"t_one"}},{{"tab":"t_two"}}],"tabs":[{{"id":"t_one","name":"One","placements":[{first}]}},{{"id":"t_two","name":"Two","placements":[{second}]}}],"choices":[{{"default":1,"id":"c_measure","kind":"metric","label":"Measure","options":[{{"item":{{"reference":"sales.a"}}}},{{"item":{{"reference":"sales.b"}}}}],"targets":[{{"panel":"p_always","place":"value","position":0}}]}}],"default_view":{{"filters":{{"f_region":{region}}}}},"filters":[{{"control":"list","fields":[{{"reference":"stores.region"}}],"id":"f_region","scope":{{"level":"dashboard"}}{more}}},{{"control":"list","fields":[{{"reference":"stores.city"}}],"id":"f_city","scope":{{"level":"dashboard"}}}}],"panels":[{always},{sometimes}]}}"#
    );
    read_dashboard(&read(&text, ContractName::Dashboard)).unwrap()
}

/// The dashboard whose region is North by default.
fn of_north() -> DashboardDocument {
    dashboard(&values("North"), "", r#"{"screen_is":"computer"}"#)
}

/// The filter value of the one member `name`.
fn values(name: &str) -> String {
    format!(r#"{{"form":"values","values":["{name}"]}}"#)
}

/// The view state of `form` with the members `more`.
fn state(form: &str, more: &str) -> ViewStateDocument {
    let made_on = match form {
        "complete" => format!(r#","made_on":"{VERSION}""#),
        _ => String::new(),
    };
    let text = format!(
        r#"{{"contract":"ceyx.view_state","contract_version":"1.0.0","dashboard":"d_sales","form":"{form}"{made_on}{more}}}"#
    );
    read_view_state(&read(&text, ContractName::ViewState)).unwrap()
}

/// What was dropped: its kind and its `id`.
type Dropped = Vec<(String, String)>;

/// `asked` applied to `definition`: the state, and what was dropped.
fn on(
    definition: &DashboardDocument,
    asked: Option<&ViewStateDocument>,
) -> Result<(Node, Dropped), &'static str> {
    let version = Identity::parse(VERSION).unwrap();
    let applied = applied(definition, &version, asked, None).map_err(|it| it.code_text())?;
    let dropped = applied.dropped.iter();
    let dropped = dropped.map(|item| (item.kind.as_str().to_owned(), item.id.as_str().to_owned()));
    Ok((write_view_state(&applied.view), dropped.collect()))
}

/// The first member of the filter `filter` in `view`; its form when it has none.
fn filter<'a>(view: &'a Node, filter: &str) -> &'a str {
    let value = member(member(view, "filters").unwrap(), filter).unwrap();
    match items(value, "values").first() {
        Some(Node::Text(member)) => member,
        _ => text(value, "form").unwrap(),
    }
}

#[test]
fn con_8_2_the_view_that_applies_names_every_filter_and_every_choice() {
    let (view, dropped) = on(&of_north(), None).unwrap();
    assert_eq!(text(&view, "form"), Some("complete"));
    assert_eq!(text(&view, "made_on"), Some(VERSION));
    assert_eq!(filter(&view, "f_region"), "North");
    // CON-8.10, case 7: a filter with no value chosen is "All".
    assert_eq!(filter(&view, "f_city"), "all");
    let choices = member(&view, "choices").unwrap();
    assert_eq!(integer(choices, "c_measure"), Some(1));
    assert_eq!(text(member(&view, "tab").unwrap(), "id"), Some("t_one"));
    assert_eq!(dropped, []);
}

#[test]
fn con_8_16_case_2_a_complete_state_keeps_its_values_when_the_author_changes_the_default() {
    let north = format!(r#","filters":{{"f_region":{}}}"#, values("North"));
    let south = dashboard(&values("South"), "", r#"{"screen_is":"computer"}"#);
    let complete = state("complete", &north);
    let (view, _) = on(&south, Some(&complete)).unwrap();
    assert_eq!(filter(&view, "f_region"), "North");
    let (view, _) = on(&south, Some(&state("differences", ""))).unwrap();
    assert_eq!(filter(&view, "f_region"), "South");
}

#[test]
fn con_8_4_con_9_12_case_3_what_the_version_does_not_have_is_dropped_in_the_canonical_order() {
    let asked = r#","choices":{"c_gone":0,"c_measure":0},"drill":{"p_gone":{"path":[{"field":{"reference":"a.b"},"member":"x"}]}},"filters":{"f_gone":{"form":"all"}},"full_screen":"p_other","panels":{"p_gone":{"as_table":true},"p_always":{"as_table":true}},"tab":{"id":"t_gone"}"#;
    let (view, dropped) = on(&of_north(), Some(&state("complete", asked))).unwrap();
    let named: Vec<(&str, &str)> = dropped
        .iter()
        .map(|(kind, id)| (kind.as_str(), id.as_str()))
        .collect();
    let expected = [
        ("choice", "c_gone"),
        ("panel", "p_gone"),
        ("filter", "f_gone"),
        ("panel", "p_other"),
        ("tab", "t_gone"),
    ];
    assert_eq!(named, expected);
    assert_eq!(
        integer(member(&view, "choices").unwrap(), "c_measure"),
        Some(0)
    );
    let panels = member(&view, "panels").unwrap();
    assert!(member(panels, "p_always").is_some());
    for gone in ["drill", "full_screen"] {
        assert!(member(&view, gone).is_none(), "{gone}");
    }
    assert_eq!(text(member(&view, "tab").unwrap(), "id"), Some("t_one"));
}

#[test]
fn con_8_17_case_13_a_locked_filter_and_a_required_one_are_not_to_be_changed() {
    let other = format!(r#","filters":{{"f_region":{}}}"#, values("South"));
    let same = format!(r#","filters":{{"f_region":{}}}"#, values("North"));
    let cleared = r#","filters":{"f_region":{"form":"all"}}"#.to_owned();
    let refused = Err("CYX_VIEW_NOT_ALLOWED");
    let cases = [
        (r#","locked":true"#, &other, false),
        (r#","locked":true"#, &cleared, false),
        (r#","locked":true"#, &same, true),
        (r#","required":true"#, &cleared, false),
        (r#","required":true"#, &other, true),
        ("", &cleared, true),
    ];
    for (more, asked, is_accepted) in cases {
        let definition = dashboard(&values("North"), more, r#"{"screen_is":"computer"}"#);
        let found = on(&definition, Some(&state("differences", asked))).map(|_| ());
        let expected = if is_accepted { Ok(()) } else { refused };
        assert_eq!(found, expected, "{more} {asked}");
    }
    let mut other = state("differences", "");
    other.dashboard = Identifier::parse("d_other").unwrap();
    assert_eq!(on(&of_north(), Some(&other)).map(|_| ()), refused);
}

#[test]
fn con_9_6_con_2_7_the_conditions_look_at_the_screen_and_the_state_and_never_at_data() {
    let shows = |visible_when: &str, more: &str, screen| {
        let definition = dashboard(&values("North"), "", visible_when);
        let asked = state("differences", more);
        let version = Identity::parse(VERSION).unwrap();
        let view = applied(&definition, &version, Some(&asked), None)
            .unwrap()
            .view;
        let shown = ShownPanels::of(&definition, &view, screen);
        assert!(shown.has_panel(&Identifier::parse("p_always").unwrap()));
        assert!(shown.has_filter(&Identifier::parse("f_city").unwrap()));
        assert!(!shown.has_filter(&Identifier::parse("p_always").unwrap()));
        shown.has_panel(&Identifier::parse("p_sometimes").unwrap())
    };
    let computer = PanelRequestScreen::Computer;
    let is_computer = r#"{"screen_is":"computer"}"#;
    assert!(shows(is_computer, "", computer));
    assert!(!shows(is_computer, "", PanelRequestScreen::Phone));
    let two = r#","filters":{"f_region":{"form":"values","values":["a","b"]}}"#;
    let all = r#","filters":{"f_region":{"form":"all"}}"#;
    let cases = [
        (r#"{"filter_has_value":"f_region"}"#, [true, true, false]),
        (
            r#"{"filter_has_no_value":"f_region"}"#,
            [false, false, true],
        ),
        (
            r#"{"filter_has_one_value":"f_region"}"#,
            [true, false, false],
        ),
    ];
    for (test, expected) in cases {
        let found = ["", two, all].map(|more| shows(test, more, computer));
        assert_eq!(found, expected, "{test}");
    }
    let second = r#"{"choice_is":{"choice":"c_measure","option":1}}"#;
    assert!(shows(second, "", computer));
    assert!(!shows(second, r#","choices":{"c_measure":0}"#, computer));
    // Every test holds, or it is not shown.
    let both = format!("{is_computer},{second}");
    assert!(!shows(&both, "", PanelRequestScreen::Tablet));
}

/// The refusal of the limits of the state with `more`: its code, its place, its limit and what is
/// accepted.
fn limit(more: &str) -> Option<(String, String, String, i64)> {
    let place = JsonPointer::root().property("view").property("state");
    let refused = check_view_limits(&state("differences", more), &place).err()?;
    let finding = &refused.findings().as_slice()[0];
    let [AcceptedValue::Integer(accepted)] = finding.accepted() else {
        panic!("{finding:?}");
    };
    Some((
        finding.code().as_str().to_owned(),
        finding.place().as_str().to_owned(),
        finding.limit().unwrap().name().as_str().to_owned(),
        *accepted,
    ))
}

/// `count` texts of a list.
fn texts(count: usize) -> String {
    let texts: Vec<String> = (0..count).map(|it| format!(r#""{it}""#)).collect();
    texts.join(",")
}

/// The member `filters` whose one filter has `values`.
fn of_filter(values: &str) -> String {
    format!(r#","filters":{{"f_region":{{"form":"values","values":[{values}]}}}}"#)
}

/// The member `drill` of a panel at `steps` steps.
fn drill(steps: usize) -> String {
    let steps = vec![r#"{"field":{"reference":"a.b"},"member":"x"}"#; steps].join(",");
    format!(r#","drill":{{"p_always":{{"path":[{steps}]}}}}"#)
}

/// The member `selections` with `count` selections of `values` values each.
fn selections(count: usize, values: usize) -> String {
    let values = texts(values);
    let selection = format!(
        r#"{{"panel":"p_always","mode":"filter","kind":"members","field":{{"reference":"a.b"}},"values":[{values}]}}"#
    );
    format!(r#","selections":[{}]"#, vec![selection; count].join(","))
}

/// A text of `characters` characters, in JSON.
fn text_of(characters: usize) -> String {
    format!(r#""{}""#, "é".repeat(characters))
}

#[test]
fn con_8_18_cases_11_and_35_each_limit_says_its_name_and_its_value() {
    let large = "CYX_VIEW_TOO_LARGE";
    let selection = "CYX_VIEW_SELECTION_TOO_LARGE";
    let values = "/filters/f_region/values";
    let first = "/filters/f_region/values/0";
    #[rustfmt::skip]
    let cases = [
        (drill(13), large, "/drill/p_always/path", "path_items", 12),
        (of_filter(&texts(1_001)), large, values, "values_items", 1_000),
        (of_filter(&text_of(501)), large, first, "text_length", 500),
        (selections(1, 1_001), selection, "/selections/0/values", "values_items", 1_000),
        (selections(21, 1), large, "/selections", "selections_items", 20),
    ];
    for (more, code, place, name, accepted) in cases {
        let place = format!("/view/state{place}");
        let expected = (code.to_owned(), place, name.to_owned(), accepted);
        assert_eq!(limit(&more), Some(expected));
    }
    let accepted = [
        drill(12),
        of_filter(&texts(1_000)),
        of_filter(&text_of(500)),
        selections(1, 1_000),
        selections(20, 1),
    ];
    for more in accepted {
        assert_eq!(limit(&more), None);
    }
    let whole = of_filter(&vec![format!(r#""{}""#, "x".repeat(500)); 200].join(","));
    let (code, place, name, most) = limit(&whole).unwrap();
    assert_eq!((code.as_str(), place.as_str()), (large, "/view/state"));
    assert_eq!((name.as_str(), most), ("document_bytes", 65_536));
}
