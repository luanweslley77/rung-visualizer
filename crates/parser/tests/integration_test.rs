use parser::ast::DataType;

const SAMPLE: &str = r#"
version: 4
origin: studio
aoi:
  name: TestAoi
  description: Test description
  tags:
    input:
      - name: Start
        dataType: BOOL
    output:
      - name: Running
        dataType: BOOL
    local: []
  routines:
    Main:
      type: ld
      content: XIC(Start)OTE(Running);
"#;

#[test]
fn test_parse_basic_header() {
    let rungs = parser::parser::parse_str(SAMPLE).unwrap();
    assert_eq!(rungs.version, 4);
    assert_eq!(rungs.origin, "studio");
    assert_eq!(rungs.aoi.name, "TestAoi");
}

#[test]
fn test_parse_input_tag() {
    let rungs = parser::parser::parse_str(SAMPLE).unwrap();
    let input = &rungs.aoi.tags.input;
    assert_eq!(input.len(), 1);
    assert_eq!(input[0].name, "Start");
    assert_eq!(input[0].data_type, DataType::Bool);
}

#[test]
fn test_parse_output_tag() {
    let rungs = parser::parser::parse_str(SAMPLE).unwrap();
    let output = &rungs.aoi.tags.output;
    assert_eq!(output.len(), 1);
    assert_eq!(output[0].name, "Running");
    assert_eq!(output[0].data_type, DataType::Bool);
}

#[test]
fn test_parse_routine_content() {
    let rungs = parser::parser::parse_str(SAMPLE).unwrap();
    let main = &rungs.aoi.routines["Main"];
    assert_eq!(main.rung_type, "ld");
    assert_eq!(main.content, "XIC(Start)OTE(Running);");
}

#[test]
fn test_parse_real_file() {
    let rungs = parser::parser::parse_file("../../samples/SemaforoComCruzamento.rungs").unwrap();
    assert_eq!(rungs.aoi.name, "SemaforoComCruzamento");
}
