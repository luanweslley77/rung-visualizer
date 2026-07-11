use parser::parser::parse_ladder;

#[test]
fn test_render_returns_svg_string() {
    let networks = parse_ladder("XIC(A)OTE(B);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.starts_with("<svg"));
    assert!(svg.ends_with("</svg>"));
    assert!(svg.contains("viewBox"));
}

#[test]
fn test_svg_contains_power_rails() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains("lr"));
    assert!(svg.contains("|"));
}

#[test]
fn test_svg_contains_tag_text() {
    let networks = parse_ladder("XIC(Sensor1);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains("Sensor1"));
}

#[test]
fn test_svg_contains_xio_slash() {
    let networks = parse_ladder("XIO(Sensor2);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains("/"));
    assert!(svg.contains("Sensor2"));
}

#[test]
fn test_svg_contains_ote() {
    let networks = parse_ladder("OTE(CoilA);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains("CoilA"));
}

#[test]
fn test_svg_contains_ton_block() {
    let networks = parse_ladder("TON(Timer1);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains("TON"));
    assert!(svg.contains("Timer1"));
}

#[test]
fn test_svg_contains_ctu_block() {
    let networks = parse_ladder("CTU(Counter1);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains("CTU"));
    assert!(svg.contains("Counter1"));
}

#[test]
fn test_svg_contains_compare_symbols() {
    let networks = parse_ladder("EQ(A,B)GT(C,D);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains("=="));
    assert!(svg.contains(">"));
}

#[test]
fn test_svg_contains_all_instruction_types() {
    let networks = parse_ladder(
        "XIC(A)XIO(B)OTE(C)OTL(D)OTU(E)ONS(F)TON(G)TOF(H)RTO(I)CTU(J)CTD(K)RES(L)EQ(M,N);",
    )
    .unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains("CTU"));
    assert!(svg.contains("CTD"));
    assert!(svg.contains("RES"));
    assert!(svg.contains("O"));
}

#[test]
fn test_svg_contains_parallel_junctions() {
    let networks = parse_ladder("XIC(A)[XIC(B),XIC(C)]OTE(D);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains("+"));
}

#[test]
fn test_svg_contains_interactive_js() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains("<script>"));
    assert!(svg.contains("scale("));
}

#[test]
fn test_svg_has_ladder_content_group() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.contains(r#"id="ladder-content""#));
}

#[test]
fn test_multiple_networks_svg() {
    let networks = parse_ladder("XIC(A)OTE(B);XIC(C)OTE(D);").unwrap();
    let grid = ascii::ascii_layout(&networks, None);
    let svg = render::render_svg(&grid);
    assert!(svg.starts_with("<svg"));
    assert!(svg.ends_with("</svg>"));
    assert!(svg.contains("A"));
    assert!(svg.contains("B"));
    assert!(svg.contains("C"));
    assert!(svg.contains("D"));
}
