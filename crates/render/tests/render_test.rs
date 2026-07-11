use parser::parser::parse_ladder;

#[test]
fn test_render_returns_svg_string() {
    let networks = parse_ladder("XIC(A)OTE(B);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.starts_with("<svg"));
    assert!(svg.ends_with("</svg>"));
    assert!(svg.contains("viewBox"));
}

#[test]
fn test_svg_contains_power_rails() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("power-rail-left"));
    assert!(svg.contains("power-rail-right"));
}

#[test]
fn test_svg_contains_wires() {
    let networks = parse_ladder("XIC(A)OTE(B);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("wire-h"));
}

#[test]
fn test_svg_contains_xic() {
    let networks = parse_ladder("XIC(Sensor1);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("contact-circle"));
    assert!(svg.contains("Sensor1"));
}

#[test]
fn test_svg_contains_xio() {
    let networks = parse_ladder("XIO(Sensor2);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("contact-slash"));
    assert!(svg.contains("Sensor2"));
}

#[test]
fn test_svg_contains_ote() {
    let networks = parse_ladder("OTE(CoilA);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("coil-paren"));
    assert!(svg.contains("CoilA"));
}

#[test]
fn test_svg_contains_ton_block() {
    let networks = parse_ladder("TON(Timer1);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("TON"));
    assert!(svg.contains("Timer1"));
    assert!(svg.contains("EN"));
    assert!(svg.contains("DN"));
    assert!(svg.contains("TT"));
}

#[test]
fn test_svg_contains_ctu_block() {
    let networks = parse_ladder("CTU(Counter1);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("CTU"));
    assert!(svg.contains("Counter1"));
    assert!(svg.contains("CU"));
    assert!(svg.contains("CD"));
}

#[test]
fn test_svg_contains_compare_symbols() {
    let networks = parse_ladder("EQ(A,B)GT(C,D);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("=="));
    assert!(svg.contains(">"));
}

#[test]
fn test_svg_contains_all_instruction_types() {
    let networks = parse_ladder(
        "XIC(A)XIO(B)OTE(C)OTL(D)OTU(E)ONS(F)TON(G)TOF(H)RTO(I)CTU(J)CTD(K)RES(L)EQ(M,N);",
    )
    .unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("TON"));
    assert!(svg.contains("TOF"));
    assert!(svg.contains("RTO"));
    assert!(svg.contains("CTU"));
    assert!(svg.contains("CTD"));
    assert!(svg.contains("ONS"));
    assert!(svg.contains("RES"));
}

#[test]
fn test_svg_contains_parallel_junctions() {
    let networks = parse_ladder("XIC(A)[XIC(B),XIC(C)]OTE(D);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("junction"));
}

#[test]
fn test_svg_contains_interactive_js() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("<script>"));
    assert!(svg.contains("scale("));
}

#[test]
fn test_svg_static_omits_js() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg_static(&result);
    assert!(!svg.contains("<script>"));
}

#[test]
fn test_svg_has_ladder_content_group() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains(r#"id="ladder-content""#));
}

#[test]
fn test_multiple_networks_svg() {
    let networks = parse_ladder("XIC(A)OTE(B);XIC(C)OTE(D);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.starts_with("<svg"));
    assert!(svg.ends_with("</svg>"));
    assert!(svg.contains("A"));
    assert!(svg.contains("B"));
    assert!(svg.contains("C"));
    assert!(svg.contains("D"));
}

#[test]
fn test_render_honors_element_positions() {
    let networks = parse_ladder("XIC(A)XIO(B);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let svg = render::render_svg(&result);
    assert!(svg.contains("contact-circle"));
    let cnt = svg.matches("contact-circle").count();
    assert!(cnt >= 4, "expected at least 4 contact circles for XIC+XIO");
}
