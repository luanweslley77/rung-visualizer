use ascii::ascii_layout;
use parser::parser::{parse_ladder, parse_str};

const SAMPLE: &str = include_str!("../../../samples/SemaforoComCruzamento.rungs");

#[test]
fn show_all_networks() {
    let rungs = parse_str(SAMPLE).unwrap();
    let content = &rungs.aoi.routines["Logic"].content;
    let networks = parse_ladder(content).unwrap();
    let grid = ascii_layout(&networks, None);
    for (i, net) in grid.networks.iter().enumerate() {
        println!("=== Network {} ===", i + 1);
        for line in &net.lines {
            println!("{}", line);
        }
        println!();
    }
    assert_eq!(grid.networks.len(), 8);
}
