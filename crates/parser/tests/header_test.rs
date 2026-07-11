use parser::ast::DataType;

const SAMPLE: &str = r#"
version: 4
origin: studio
aoi:
  name: SemaforoComCruzamento
  description: |-
    Um semáforo padrão (Verde, Amarelo, Vermelho) para carros, mas com um botão para pedestres.
  tags:
    input:
      - name: BotaoPedestreI00
        dataType: BOOL
      - name: BootstrapI10
        dataType: BOOL
      - name: FinishI11
        dataType: BOOL
    output:
      - name: CarroVerdeQ00
        dataType: BOOL
      - name: CarroAmareloQ01
        dataType: BOOL
      - name: CarroVermelhoQ02
        dataType: BOOL
      - name: PedestreVerdeQ10
        dataType: BOOL
      - name: PedestreVermelhoQ11
        dataType: BOOL
    local:
      - name: Temporizador1
        dataType: TIMER
        defaultValue:
          PRE: 10000
      - name: Contador1
        dataType: COUNTER
      - name: MemoriaM00
        dataType: BOOL
      - name: Temporizador2
        dataType: TIMER
        defaultValue:
          PRE: 3000
      - name: Temporizador3
        dataType: TIMER
        defaultValue:
          PRE: 10000
      - name: Temporizador4
        dataType: TIMER
        defaultValue:
          PRE: 3000
      - name: Temporizador5
        dataType: TIMER
      - name: MemoriaM01
        dataType: BOOL
  routines:
    Logic:
      type: ld
      content: >-
        XIO(FinishI11)[XIC(BootstrapI10),XIC(MemoriaM00)]OTE(MemoriaM00);
"#;

#[test]
fn test_parse_version_and_origin() {
    let rungs = parser::parser::parse_str(SAMPLE).unwrap();
    assert_eq!(rungs.version, 4);
    assert_eq!(rungs.origin, "studio");
}

#[test]
fn test_parse_aoi_info() {
    let rungs = parser::parser::parse_str(SAMPLE).unwrap();
    assert_eq!(rungs.aoi.name, "SemaforoComCruzamento");
    assert!(rungs.aoi.description.contains("semáforo padrão"));
}

#[test]
fn test_parse_tags_count() {
    let rungs = parser::parser::parse_str(SAMPLE).unwrap();
    assert_eq!(rungs.aoi.tags.input.len(), 3);
    assert_eq!(rungs.aoi.tags.output.len(), 5);
    assert_eq!(rungs.aoi.tags.local.len(), 8);
}

#[test]
fn test_parse_tag_details() {
    let rungs = parser::parser::parse_str(SAMPLE).unwrap();
    let input_tags = &rungs.aoi.tags.input;
    assert_eq!(input_tags[0].name, "BotaoPedestreI00");
    assert_eq!(input_tags[0].data_type, DataType::Bool);
}

#[test]
fn test_parse_tag_default_value() {
    let rungs = parser::parser::parse_str(SAMPLE).unwrap();
    let t1 = &rungs.aoi.tags.local[0];
    assert_eq!(t1.name, "Temporizador1");
    assert_eq!(t1.data_type, DataType::Timer);
    let dv = t1.default_value.as_ref().unwrap();
    assert_eq!(dv["PRE"].as_i64(), Some(10000));
}

#[test]
fn test_parse_routines() {
    let rungs = parser::parser::parse_str(SAMPLE).unwrap();
    let logic = rungs.aoi.routines.get("Logic").unwrap();
    assert_eq!(logic.rung_type, "ld");
    assert!(logic.content.contains("XIO(FinishI11)"));
}

#[test]
fn test_parse_real_file() {
    let rungs = parser::parser::parse_file("../../samples/SemaforoComCruzamento.rungs").unwrap();
    assert_eq!(rungs.aoi.name, "SemaforoComCruzamento");
}
