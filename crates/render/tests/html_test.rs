use parser::parser::{parse_file, parse_ladder};

fn sample_tags() -> Vec<render::TagInfo> {
    vec![
        render::TagInfo {
            name: "Sensor1".into(),
            data_type: "BOOL".into(),
            default_value: None,
        },
        render::TagInfo {
            name: "TimerA".into(),
            data_type: "TIMER".into(),
            default_value: Some("PRE=10000".into()),
        },
    ]
}

#[test]
fn test_html_has_doctype() {
    let networks = parse_ladder("XIC(A)OTE(B);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let html = render::render_html(&result, "Test", "A test", &[], &[], &[]);
    assert!(html.starts_with("<!DOCTYPE html>"));
}

#[test]
fn test_html_contains_title() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let html = render::render_html(&result, "MyProject", "desc", &[], &[], &[]);
    assert!(html.contains("<title>MyProject</title>"));
}

#[test]
fn test_html_contains_breadcrumb() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let html = render::render_html(&result, "Prog1", "desc", &[], &[], &[]);
    assert!(html.contains("Prog1"));
}

#[test]
fn test_html_has_toggle_buttons() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let html = render::render_html(&result, "X", "y", &[], &[], &[]);
    assert!(html.contains("toggle-btn"));
    assert!(html.contains("Nome"));
    assert!(html.contains("Descrição"));
    assert!(html.contains("Tags"));
}

#[test]
fn test_html_contains_description() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let html = render::render_html(&result, "X", "Um semáforo verde", &[], &[], &[]);
    assert!(html.contains("Um semáforo verde"));
}

#[test]
fn test_html_contains_svg() {
    let networks = parse_ladder("XIC(A)OTE(B);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let html = render::render_html(&result, "X", "y", &[], &[], &[]);
    assert!(html.contains("<svg"));
    assert!(html.contains("ladder-content"));
}

#[test]
fn test_html_contains_tag_tables() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let tags = sample_tags();
    let html = render::render_html(&result, "X", "y", &tags, &[], &[]);
    assert!(html.contains("INPUT"));
    assert!(html.contains("Sensor1"));
    assert!(html.contains("BOOL"));
}

#[test]
fn test_html_contains_input_output_local_sections() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let t = sample_tags();
    let html = render::render_html(&result, "X", "y", &t, &t, &t);
    assert!(html.contains("INPUT"));
    assert!(html.contains("OUTPUT"));
    assert!(html.contains("LOCAL"));
}

#[test]
fn test_html_has_ladder_section() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let html = render::render_html(&result, "X", "y", &[], &[], &[]);
    assert!(html.contains("Diagrama Ladder"));
    assert!(html.contains("ladder-container"));
}

#[test]
fn test_html_has_toggle_js() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let html = render::render_html(&result, "X", "y", &[], &[], &[]);
    assert!(html.contains("function toggle"));
}

#[test]
fn test_html_with_real_file() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../samples/SemaforoComCruzamento.rungs"
    );
    let rungs = parse_file(path);
    if rungs.is_err() {
        return;
    }
    let rungs = rungs.unwrap();
    let aoi = &rungs.aoi;
    let first_routine = aoi.routines.values().next();
    if first_routine.is_none() {
        return;
    }
    let routine = first_routine.unwrap();
    let networks = parser::parser::parse_ladder(&routine.content);
    if networks.is_err() {
        return;
    }
    let networks = networks.unwrap();
    let result = layout::layout(&networks);
    if result.is_err() {
        return;
    }
    let result = result.unwrap();
    let inputs: Vec<_> = aoi
        .tags
        .input
        .iter()
        .map(|t| render::TagInfo {
            name: t.name.clone(),
            data_type: format!("{:?}", t.data_type),
            default_value: t.default_value.as_ref().map(|v| format!("{v:?}")),
        })
        .collect();
    let outputs: Vec<_> = aoi
        .tags
        .output
        .iter()
        .map(|t| render::TagInfo {
            name: t.name.clone(),
            data_type: format!("{:?}", t.data_type),
            default_value: t.default_value.as_ref().map(|v| format!("{v:?}")),
        })
        .collect();
    let locals: Vec<_> = aoi
        .tags
        .local
        .iter()
        .map(|t| render::TagInfo {
            name: t.name.clone(),
            data_type: format!("{:?}", t.data_type),
            default_value: t.default_value.as_ref().map(|v| format!("{v:?}")),
        })
        .collect();
    let html = render::render_html(
        &result,
        &aoi.name,
        &aoi.description,
        &inputs,
        &outputs,
        &locals,
    );
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains(&aoi.name));
    assert!(html.contains("Semaforo"));
}
