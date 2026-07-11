use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RungsFile {
    pub version: u32,
    pub origin: String,
    pub aoi: AoiInfo,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AoiInfo {
    pub name: String,
    pub description: String,
    pub tags: Tags,
    pub routines: HashMap<String, Routine>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Tags {
    pub input: Vec<Tag>,
    pub output: Vec<Tag>,
    pub local: Vec<Tag>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Tag {
    pub name: String,
    #[serde(rename = "dataType")]
    pub data_type: DataType,
    #[serde(default, rename = "defaultValue")]
    pub default_value: Option<HashMap<String, serde_yaml::Value>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum DataType {
    Bool,
    Timer,
    Counter,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Routine {
    #[serde(rename = "type")]
    pub rung_type: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Network {
    pub elements: Vec<NetworkElement>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NetworkElement {
    Instr(Instruction),
    Parallel(Vec<Vec<NetworkElement>>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    Xic {
        tag: String,
    },
    Xio {
        tag: String,
    },
    Ote {
        tag: String,
    },
    Otl {
        tag: String,
    },
    Otu {
        tag: String,
    },
    Ons {
        tag: String,
    },
    Ton {
        tag: String,
    },
    Tof {
        tag: String,
    },
    Rto {
        tag: String,
    },
    Ctu {
        tag: String,
    },
    Ctd {
        tag: String,
    },
    Res {
        tag: String,
    },
    Eq {
        tag_a: String,
        tag_b: String,
    },
    Ne {
        tag_a: String,
        tag_b: String,
    },
    Gt {
        tag_a: String,
        tag_b: String,
    },
    Ge {
        tag_a: String,
        tag_b: String,
    },
    Lt {
        tag_a: String,
        tag_b: String,
    },
    Le {
        tag_a: String,
        tag_b: String,
    },
    Limit {
        tag: String,
        low: String,
        high: String,
    },
}
