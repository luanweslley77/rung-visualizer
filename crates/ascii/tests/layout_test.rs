use ascii::ascii_layout;
use parser::parser::{parse_ladder, parse_str};

#[test]
fn keeps_tags_clear_of_function_block_borders() {
    let rungs = parse_str(include_str!("../../../samples/SemaforoComCruzamento.rungs")).unwrap();
    let content = &rungs.aoi.routines["Logic"].content;
    let networks = parse_ladder(content).unwrap();

    let grid = ascii_layout(&networks, None);
    let timer_rung = &grid.networks[1];

    assert!(
        timer_rung
            .lines
            .iter()
            .any(|line| line.contains("Temporizador2.EN "))
    );
    assert!(timer_rung.lines.iter().any(|line| line.contains("+")));
}

#[test]
fn gives_parallel_branches_separate_lanes() {
    let networks = parse_ladder("XIO(Stop)[XIC(Start),XIC(Hold)]OTE(Run);").unwrap();

    let grid = ascii_layout(&networks, None);
    let lines = &grid.networks[0].lines;

    assert!(lines.iter().any(|line| line.contains("Start")));
    assert!(lines.iter().any(|line| line.contains("Hold")));
    let start_row = lines
        .iter()
        .position(|line| line.contains("Start"))
        .unwrap();
    let hold_row = lines.iter().position(|line| line.contains("Hold")).unwrap();

    assert_ne!(start_row, hold_row);
    assert!(lines.iter().filter(|line| line.contains('+')).count() >= 2);
    assert!(lines.iter().all(|line| line.len() == lines[0].len()));
}
