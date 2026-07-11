use parser::ast::*;

#[derive(Debug, Clone, PartialEq)]
pub enum ElementKind {
    PowerRailLeft,
    PowerRailRight,
    Xic,
    Xio,
    Ote,
    Otl,
    Otu,
    Ons,
    Ton,
    Tof,
    Rto,
    Ctu,
    Ctd,
    Res,
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
    Limit,
    WireHorizontal,
    WireVertical,
    WireJunction,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedElement {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub kind: ElementKind,
    pub tag: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutNetwork {
    pub elements: Vec<PlacedElement>,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutResult {
    pub networks: Vec<LayoutNetwork>,
}

#[derive(Debug)]
pub enum LayoutError {
    Internal(String),
}

impl std::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LayoutError::Internal(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for LayoutError {}

pub fn layout(networks: &[Network]) -> Result<LayoutResult, LayoutError> {
    let mut result = Vec::new();
    for network in networks {
        result.push(layout_network(network)?);
    }
    Ok(LayoutResult { networks: result })
}

const RAIL_WIDTH: f64 = 10.0;
const RAIL_GAP: f64 = 40.0;
const CONTACT_WIDTH: f64 = 40.0;
const CONTACT_HEIGHT: f64 = 30.0;
const COIL_WIDTH: f64 = 40.0;
const COIL_HEIGHT: f64 = 30.0;
const BLOCK_WIDTH: f64 = 160.0;
const BLOCK_HEIGHT: f64 = 60.0;
const COMPARE_WIDTH: f64 = 100.0;
const COMPARE_HEIGHT: f64 = 40.0;
const PADDING: f64 = 20.0;
const ROW_HEIGHT: f64 = 30.0;
const BRANCH_SPACING: f64 = 40.0;

fn element_size(kind: &ElementKind) -> (f64, f64) {
    match kind {
        ElementKind::PowerRailLeft | ElementKind::PowerRailRight => (RAIL_WIDTH, 0.0),
        ElementKind::Xic | ElementKind::Xio => (CONTACT_WIDTH, CONTACT_HEIGHT),
        ElementKind::Ote | ElementKind::Otl | ElementKind::Otu | ElementKind::Ons => {
            (COIL_WIDTH, COIL_HEIGHT)
        }
        ElementKind::Ton | ElementKind::Tof | ElementKind::Rto => (BLOCK_WIDTH, BLOCK_HEIGHT),
        ElementKind::Ctu | ElementKind::Ctd => (BLOCK_WIDTH, BLOCK_HEIGHT),
        ElementKind::Res => (COIL_WIDTH, COIL_HEIGHT),
        ElementKind::Eq
        | ElementKind::Ne
        | ElementKind::Gt
        | ElementKind::Ge
        | ElementKind::Lt
        | ElementKind::Le => (COMPARE_WIDTH, COMPARE_HEIGHT),
        ElementKind::Limit => (120.0, 40.0),
        ElementKind::WireHorizontal | ElementKind::WireVertical | ElementKind::WireJunction => {
            (0.0, 0.0)
        }
    }
}

fn instruction_to_kind(instr: &Instruction) -> ElementKind {
    match instr {
        Instruction::Xic { .. } => ElementKind::Xic,
        Instruction::Xio { .. } => ElementKind::Xio,
        Instruction::Ote { .. } => ElementKind::Ote,
        Instruction::Otl { .. } => ElementKind::Otl,
        Instruction::Otu { .. } => ElementKind::Otu,
        Instruction::Ons { .. } => ElementKind::Ons,
        Instruction::Ton { .. } => ElementKind::Ton,
        Instruction::Tof { .. } => ElementKind::Tof,
        Instruction::Rto { .. } => ElementKind::Rto,
        Instruction::Ctu { .. } => ElementKind::Ctu,
        Instruction::Ctd { .. } => ElementKind::Ctd,
        Instruction::Res { .. } => ElementKind::Res,
        Instruction::Eq { .. } => ElementKind::Eq,
        Instruction::Ne { .. } => ElementKind::Ne,
        Instruction::Gt { .. } => ElementKind::Gt,
        Instruction::Ge { .. } => ElementKind::Ge,
        Instruction::Lt { .. } => ElementKind::Lt,
        Instruction::Le { .. } => ElementKind::Le,
        Instruction::Limit { .. } => ElementKind::Limit,
    }
}

fn instruction_tag(instr: &Instruction) -> String {
    match instr {
        Instruction::Xic { tag }
        | Instruction::Xio { tag }
        | Instruction::Ote { tag }
        | Instruction::Otl { tag }
        | Instruction::Otu { tag }
        | Instruction::Ons { tag }
        | Instruction::Ton { tag }
        | Instruction::Tof { tag }
        | Instruction::Rto { tag }
        | Instruction::Ctu { tag }
        | Instruction::Ctd { tag }
        | Instruction::Res { tag } => tag.clone(),
        Instruction::Eq { tag_a, tag_b }
        | Instruction::Ne { tag_a, tag_b }
        | Instruction::Gt { tag_a, tag_b }
        | Instruction::Ge { tag_a, tag_b }
        | Instruction::Lt { tag_a, tag_b }
        | Instruction::Le { tag_a, tag_b } => format!("{tag_a},{tag_b}"),
        Instruction::Limit { low, tag, high } => format!("{low},{tag},{high}"),
    }
}

fn layout_network(network: &Network) -> Result<LayoutNetwork, LayoutError> {
    let mut elements = Vec::new();

    let left_rail_x = 0.0;
    elements.push(PlacedElement {
        x: left_rail_x,
        y: 0.0,
        width: RAIL_WIDTH,
        height: 0.0,
        kind: ElementKind::PowerRailLeft,
        tag: String::new(),
    });

    let mut cursor_x = left_rail_x + RAIL_WIDTH + RAIL_GAP;

    let rung_height = layout_elements(&network.elements, &mut elements, &mut cursor_x, 0.0)?;

    let right_rail_x = cursor_x + RAIL_GAP;
    elements.push(PlacedElement {
        x: right_rail_x,
        y: 0.0,
        width: RAIL_WIDTH,
        height: 0.0,
        kind: ElementKind::PowerRailRight,
        tag: String::new(),
    });

    let total_width = right_rail_x + RAIL_WIDTH;
    let total_height = rung_height
        + (if rung_height > ROW_HEIGHT {
            0.0
        } else {
            ROW_HEIGHT
        });

    Ok(LayoutNetwork {
        elements,
        width: total_width,
        height: total_height,
    })
}

fn layout_elements(
    elems: &[NetworkElement],
    elements: &mut Vec<PlacedElement>,
    cursor_x: &mut f64,
    y: f64,
) -> Result<f64, LayoutError> {
    let mut max_height = ROW_HEIGHT;

    for elem in elems {
        match elem {
            NetworkElement::Instr(instr) => {
                let kind = instruction_to_kind(instr);
                let (w, h) = element_size(&kind);
                let tag = instruction_tag(instr);

                elements.push(PlacedElement {
                    x: *cursor_x,
                    y: y + (ROW_HEIGHT - h) / 2.0,
                    width: w,
                    height: h,
                    kind,
                    tag,
                });

                elements.push(PlacedElement {
                    x: *cursor_x + w,
                    y: y + ROW_HEIGHT / 2.0,
                    width: PADDING,
                    height: 0.0,
                    kind: ElementKind::WireHorizontal,
                    tag: String::new(),
                });

                *cursor_x += w + PADDING;
                if h > max_height {
                    max_height = h;
                }
            }
            NetworkElement::Parallel(branches) => {
                let mut branch_widths = Vec::new();
                let branch_count = branches.len();

                for branch in branches {
                    let bw = measure_series_width(branch);
                    branch_widths.push(bw);
                }
                let max_branch_w = branch_widths.into_iter().fold(0.0, f64::max);

                let branch_y_start = y;
                let branch_area_height = (branch_count as f64) * ROW_HEIGHT
                    + (branch_count.saturating_sub(1) as f64) * BRANCH_SPACING;

                for (i, branch) in branches.iter().enumerate() {
                    let by = branch_y_start + (i as f64) * (ROW_HEIGHT + BRANCH_SPACING);
                    let mut bx = *cursor_x;
                    layout_series(branch, elements, &mut bx, by)?;
                }

                let mid_y = branch_y_start + branch_area_height / 2.0;

                let bus_x = *cursor_x - 5.0;
                elements.push(PlacedElement {
                    x: bus_x,
                    y: branch_y_start,
                    width: 0.0,
                    height: 0.0,
                    kind: ElementKind::WireJunction,
                    tag: String::new(),
                });

                elements.push(PlacedElement {
                    x: bus_x,
                    y: branch_y_start + branch_area_height,
                    width: 0.0,
                    height: 0.0,
                    kind: ElementKind::WireJunction,
                    tag: String::new(),
                });

                elements.push(PlacedElement {
                    x: bus_x,
                    y: branch_y_start,
                    width: 0.0,
                    height: branch_area_height,
                    kind: ElementKind::WireVertical,
                    tag: String::new(),
                });

                *cursor_x += max_branch_w + PADDING;

                elements.push(PlacedElement {
                    x: *cursor_x - PADDING,
                    y: mid_y,
                    width: PADDING,
                    height: 0.0,
                    kind: ElementKind::WireHorizontal,
                    tag: String::new(),
                });

                if branch_area_height > max_height {
                    max_height = branch_area_height;
                }
            }
        }
    }

    Ok(max_height)
}

fn measure_series_width(instructions: &[Instruction]) -> f64 {
    let mut w = 0.0;
    for instr in instructions {
        let kind = instruction_to_kind(instr);
        let (iw, _) = element_size(&kind);
        w += iw + PADDING;
    }
    w
}

fn layout_series(
    instructions: &[Instruction],
    elements: &mut Vec<PlacedElement>,
    cursor_x: &mut f64,
    y: f64,
) -> Result<(), LayoutError> {
    for instr in instructions {
        let kind = instruction_to_kind(instr);
        let (w, h) = element_size(&kind);
        let tag = instruction_tag(instr);

        elements.push(PlacedElement {
            x: *cursor_x,
            y: y + (ROW_HEIGHT - h) / 2.0,
            width: w,
            height: h,
            kind,
            tag,
        });

        elements.push(PlacedElement {
            x: *cursor_x + w,
            y: y + ROW_HEIGHT / 2.0,
            width: PADDING,
            height: 0.0,
            kind: ElementKind::WireHorizontal,
            tag: String::new(),
        });

        *cursor_x += w + PADDING;
    }
    Ok(())
}
