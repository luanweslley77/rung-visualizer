use parser::parser::parse_ladder;

#[test]
fn test_simple_series_layout_has_elements() {
    let networks = parse_ladder("XIC(A)OTE(B);").unwrap();
    let result = layout::layout(&networks).unwrap();
    assert_eq!(result.networks.len(), 1);
    assert!(!result.networks[0].elements.is_empty());
}

#[test]
fn test_series_has_power_rails() {
    let networks = parse_ladder("XIC(A)XIO(B)OTE(C);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let net = &result.networks[0];
    let kinds: Vec<_> = net.elements.iter().map(|e| e.kind.clone()).collect();
    assert_eq!(kinds[0], layout::ElementKind::PowerRailLeft);
    assert_eq!(*kinds.last().unwrap(), layout::ElementKind::PowerRailRight);
}

#[test]
fn test_series_element_count() {
    let networks = parse_ladder("XIC(A)XIO(B)OTE(C);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let net = &result.networks[0];
    let non_wire: Vec<_> = net
        .elements
        .iter()
        .filter(|e| {
            !matches!(
                e.kind,
                layout::ElementKind::WireHorizontal
                    | layout::ElementKind::WireVertical
                    | layout::ElementKind::WireJunction
            )
        })
        .collect();
    assert_eq!(non_wire.len(), 5); // rail + XIC + XIO + OTE + rail
}

#[test]
fn test_contact_width() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let xic = &result.networks[0].elements[1]; // after left rail
    assert_eq!(xic.width, 40.0);
    assert_eq!(xic.height, 30.0);
}

#[test]
fn test_timer_width() {
    let networks = parse_ladder("TON(TimerA);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let ton = &result.networks[0].elements[1];
    assert_eq!(ton.width, 160.0);
    assert_eq!(ton.height, 60.0);
}

#[test]
fn test_elements_are_in_order() {
    let networks = parse_ladder("XIC(A)XIO(B)OTE(C);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let net = &result.networks[0];
    let tags: Vec<_> = net
        .elements
        .iter()
        .filter_map(|e| {
            if e.tag.is_empty() {
                None
            } else {
                Some(e.tag.as_str())
            }
        })
        .collect();
    assert_eq!(tags, vec!["A", "B", "C"]);
}

#[test]
fn test_x_positions_increase() {
    let networks = parse_ladder("XIC(A)XIO(B)OTE(C);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let net = &result.networks[0];
    let non_rail: Vec<_> = net
        .elements
        .iter()
        .filter(|e| {
            !matches!(
                e.kind,
                layout::ElementKind::PowerRailLeft | layout::ElementKind::PowerRailRight
            )
        })
        .collect();
    for i in 1..non_rail.len() {
        assert!(
            non_rail[i].x > non_rail[i - 1].x,
            "element {} x {} should be > previous x {}",
            i,
            non_rail[i].x,
            non_rail[i - 1].x
        );
    }
}

#[test]
fn test_parallel_branches_increase_height() {
    let single = parse_ladder("XIC(A)OTE(B);").unwrap();
    let parallel = parse_ladder("XIC(A)[XIC(B),XIC(C)]OTE(D);").unwrap();
    let single_result = layout::layout(&single).unwrap();
    let parallel_result = layout::layout(&parallel).unwrap();
    assert!(
        parallel_result.networks[0].height > single_result.networks[0].height,
        "parallel network should be taller than series"
    );
}

#[test]
fn test_total_width_includes_both_rails() {
    let networks = parse_ladder("XIC(A);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let net = &result.networks[0];
    let left = &net.elements[0];
    let right = &net.elements[net.elements.len() - 1];
    assert_eq!(left.kind, layout::ElementKind::PowerRailLeft);
    assert_eq!(right.kind, layout::ElementKind::PowerRailRight);
    assert!(right.x > left.x);
}

#[test]
fn test_multiple_networks() {
    let networks = parse_ladder("XIC(A)OTE(B);XIC(C)OTE(D);").unwrap();
    let result = layout::layout(&networks).unwrap();
    assert_eq!(result.networks.len(), 2);
    // each network: rail + XIC + wire + OTE + wire + rail = 6
    assert_eq!(result.networks[0].elements.len(), 6);
    assert_eq!(result.networks[1].elements.len(), 6);
}

#[test]
fn test_ctu_width() {
    let networks = parse_ladder("CTU(Contador1);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let ctu = &result.networks[0].elements[1];
    assert_eq!(ctu.width, 160.0);
}

#[test]
fn test_compare_width() {
    let networks = parse_ladder("EQ(A,B);").unwrap();
    let result = layout::layout(&networks).unwrap();
    let eq = &result.networks[0].elements[1];
    assert!(eq.width >= 80.0);
}

#[test]
fn test_layout_real_rung() {
    let networks =
        parse_ladder("XIO(FinishI11)[XIC(BootstrapI10),XIC(MemoriaM00)]OTE(MemoriaM00);").unwrap();
    let result = layout::layout(&networks).unwrap();
    assert_eq!(result.networks.len(), 1);
    let net = &result.networks[0];
    assert!(net.height > 30.0, "parallel rung should have height > 30");
    assert!(net.width > 100.0);
}
