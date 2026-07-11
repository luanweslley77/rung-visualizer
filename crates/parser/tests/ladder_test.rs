use parser::ast::*;
use parser::parser::parse_ladder;

#[test]
fn test_parse_single_xic() {
    let network = parse_ladder("XIC(Start);").unwrap();
    assert_eq!(network.len(), 1);
    assert_eq!(network[0].elements.len(), 1);
    assert_eq!(
        network[0].elements[0],
        NetworkElement::Instr(Instruction::Xic {
            tag: "Start".into()
        }),
    );
}

#[test]
fn test_parse_series() {
    let network = parse_ladder("XIC(A)XIO(B)OTE(C);").unwrap();
    assert_eq!(network.len(), 1);
    assert_eq!(network[0].elements.len(), 3);
}

#[test]
fn test_parse_parallel_branches() {
    let network = parse_ladder("XIC(A)[XIC(B),XIC(C)]OTE(D);").unwrap();
    assert_eq!(network.len(), 1);
    assert_eq!(network[0].elements.len(), 3);
    match &network[0].elements[1] {
        NetworkElement::Parallel(branches) => {
            assert_eq!(branches.len(), 2);
            assert_eq!(branches[0].len(), 1);
            assert_eq!(branches[1].len(), 1);
        }
        _ => panic!("expected parallel"),
    }
}

#[test]
fn test_parse_ton() {
    let network = parse_ladder("TON(Temporizador1);").unwrap();
    assert_eq!(
        network[0].elements[0],
        NetworkElement::Instr(Instruction::Ton {
            tag: "Temporizador1".into()
        }),
    );
}

#[test]
fn test_parse_ctu() {
    let network = parse_ladder("CTU(Contador1);").unwrap();
    assert_eq!(
        network[0].elements[0],
        NetworkElement::Instr(Instruction::Ctu {
            tag: "Contador1".into()
        }),
    );
}

#[test]
fn test_parse_compare_eq() {
    let network = parse_ladder("EQ(TagA,TagB);").unwrap();
    assert_eq!(
        network[0].elements[0],
        NetworkElement::Instr(Instruction::Eq {
            tag_a: "TagA".into(),
            tag_b: "TagB".into(),
        }),
    );
}

#[test]
fn test_parse_limit() {
    let network = parse_ladder("LIMIT(Low,Test,High);").unwrap();
    assert_eq!(
        network[0].elements[0],
        NetworkElement::Instr(Instruction::Limit {
            low: "Low".into(),
            tag: "Test".into(),
            high: "High".into(),
        }),
    );
}

#[test]
fn test_parse_ons() {
    let network = parse_ladder("ONS(Start);").unwrap();
    assert_eq!(
        network[0].elements[0],
        NetworkElement::Instr(Instruction::Ons {
            tag: "Start".into()
        }),
    );
}

#[test]
fn test_parse_otu_otl() {
    let network = parse_ladder("OTL(Set)OTU(Reset);").unwrap();
    assert_eq!(network[0].elements.len(), 2);
    assert_eq!(
        network[0].elements[0],
        NetworkElement::Instr(Instruction::Otl { tag: "Set".into() }),
    );
    assert_eq!(
        network[0].elements[1],
        NetworkElement::Instr(Instruction::Otu {
            tag: "Reset".into()
        }),
    );
}

#[test]
fn test_parse_res() {
    let network = parse_ladder("RES(Temporizador1);").unwrap();
    assert_eq!(
        network[0].elements[0],
        NetworkElement::Instr(Instruction::Res {
            tag: "Temporizador1".into()
        }),
    );
}

#[test]
fn test_parse_multiple_networks() {
    let networks = parse_ladder("XIC(A)OTE(B);XIC(C)OTE(D);").unwrap();
    assert_eq!(networks.len(), 2);
    assert_eq!(networks[0].elements.len(), 2);
    assert_eq!(networks[1].elements.len(), 2);
}

#[test]
fn test_parse_real_rungs() {
    let networks = parse_ladder(
        "XIO(FinishI11)[XIC(BootstrapI10),XIC(MemoriaM00)]OTE(MemoriaM00);\
         XIC(MemoriaM00)XIO(MemoriaM01)XIO(Temporizador1.DN)XIO(Temporizador2.EN)XIO(Temporizador3.EN)XIO(Temporizador4.DN)TON(Temporizador1);",
    )
    .unwrap();
    assert_eq!(networks.len(), 2);
    assert_eq!(networks[0].elements.len(), 3);
    assert_eq!(networks[1].elements.len(), 7);
    match &networks[0].elements[1] {
        NetworkElement::Parallel(branches) => assert_eq!(branches.len(), 2),
        _ => panic!("expected parallel"),
    }
}

#[test]
fn test_tof_rto() {
    let network = parse_ladder("TOF(TimerA)RTO(TimerB);").unwrap();
    assert_eq!(network[0].elements.len(), 2);
    assert_eq!(
        network[0].elements[0],
        NetworkElement::Instr(Instruction::Tof {
            tag: "TimerA".into()
        }),
    );
    assert_eq!(
        network[0].elements[1],
        NetworkElement::Instr(Instruction::Rto {
            tag: "TimerB".into()
        }),
    );
}

#[test]
fn test_all_comparisons() {
    let rungs = "EQ(A,B)NE(C,D)GT(E,F)GE(G,H)LT(I,J)LE(K,L);";
    let networks = parse_ladder(rungs).unwrap();
    assert_eq!(networks[0].elements.len(), 6);
}

#[test]
fn test_parse_invalid_instruction() {
    let result = parse_ladder("INVALID(Tag);");
    assert!(result.is_err());
}
