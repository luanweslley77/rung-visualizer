use parser::ast::*;
use std::collections::HashMap;

pub type TagDefaults = HashMap<String, HashMap<String, String>>;

pub struct AsciiGrid {
    pub networks: Vec<AsciiNetwork>,
}

pub struct AsciiNetwork {
    pub lines: Vec<String>,
}

const HDR: usize = 1;
const TAG: usize = 2;
const WIRE: usize = 3;
const BOX_W: usize = 17;
const MIN_IW: usize = 94;

struct Grid {
    cells: Vec<Vec<char>>,
    cols: usize,
}

impl Grid {
    fn new(cols: usize) -> Self {
        Self {
            cells: vec![vec![' '; cols]],
            cols,
        }
    }
    fn ensure_rows(&mut self, n: usize) {
        while self.cells.len() < n {
            self.cells.push(vec![' '; self.cols]);
        }
    }
    fn put(&mut self, r: usize, c: usize, ch: char) {
        self.ensure_rows(r + 1);
        if c < self.cols {
            self.cells[r][c] = ch;
        }
    }
    fn put_str(&mut self, r: usize, c: usize, s: &str) {
        for (i, ch) in s.chars().enumerate() {
            self.put(r, c + i, ch);
        }
    }
    fn horiz(&mut self, r: usize, from: usize, to: usize, ch: char) {
        self.ensure_rows(r + 1);
        let end = to.min(self.cols.saturating_sub(1));
        for c in from..=end {
            self.cells[r][c] = ch;
        }
    }
    fn rails(&mut self) {
        for row in &mut self.cells {
            row[0] = '|';
            row[self.cols - 1] = '|';
        }
    }
    fn lines(&self) -> Vec<String> {
        self.cells.iter().map(|r| r.iter().collect()).collect()
    }
}

pub fn ascii_layout(networks: &[Network], defaults: Option<&TagDefaults>) -> AsciiGrid {
    let iw = inner_width(networks);
    AsciiGrid {
        networks: networks
            .iter()
            .enumerate()
            .map(|(i, n)| layout_rung(n, i + 1, iw, defaults))
            .collect(),
    }
}

fn inner_width(nets: &[Network]) -> usize {
    nets.iter()
        .map(|n| measure_series(&flatten(&n.elements), 4))
        .max()
        .map_or(MIN_IW, |w| MIN_IW.max(w + 6))
}

fn flatten(elements: &[NetworkElement]) -> Vec<NetworkElement> {
    elements
        .iter()
        .flat_map(|e| match e {
            NetworkElement::Parallel(b) => {
                vec![NetworkElement::Parallel(flat_branches(b))]
            }
            other => vec![other.clone()],
        })
        .collect()
}

fn flat_branches(branches: &[Vec<NetworkElement>]) -> Vec<Vec<NetworkElement>> {
    let mut out = Vec::new();
    for b in branches {
        if b.len() == 1 {
            if let NetworkElement::Parallel(inner) = &b[0] {
                if !branches_have_box(inner) {
                    out.extend(flat_branches(inner));
                    continue;
                }
            }
        }
        out.push(b.clone());
    }
    out
}

fn branches_have_box(branches: &[Vec<NetworkElement>]) -> bool {
    branches.iter().any(|b| branch_has_box(b))
}

fn branch_has_box(b: &[NetworkElement]) -> bool {
    b.iter().any(element_has_box)
}

fn element_has_box(e: &NetworkElement) -> bool {
    match e {
        NetworkElement::Instr(i) => is_box(i),
        NetworkElement::Parallel(branches) => branches_have_box(branches),
    }
}

fn layout_rung(
    network: &Network,
    num: usize,
    iw: usize,
    defaults: Option<&TagDefaults>,
) -> AsciiNetwork {
    let mut g = Grid::new(iw + 2);
    g.horiz(WIRE, 1, iw, '-');
    g.put_str(HDR, 1, &format!(" RUNG {num:04}"));

    let elements = flatten(&network.elements);
    let mut left_elems = Vec::new();
    let mut right_elems = Vec::new();
    let mut in_right = false;
    for e in &elements {
        if !in_right && is_terminator(e) {
            in_right = true;
        }
        if in_right {
            right_elems.push(e.clone());
        } else {
            left_elems.push(e.clone());
        }
    }

    let mut pad: usize = 4;
    while pad > 2 {
        let total = measure_series(&elements, pad);
        if total + 6 <= iw {
            break;
        }
        pad -= 1;
    }

    let plan = calc_plan(&left_elems, 2, &right_elems, iw, WIRE, pad);
    let lowest = render_plan(&plan, &mut g, defaults);

    g.ensure_rows(lowest + 2);
    g.rails();
    AsciiNetwork { lines: g.lines() }
}

fn is_terminator(e: &NetworkElement) -> bool {
    matches!(e, NetworkElement::Instr(i) if is_box(i) || is_out(i))
}

struct Plan {
    nodes: Vec<PlanNode>,
    lowest_row: usize,
    slot_pad: usize,
}

enum PlanNode {
    Instr {
        x: usize,
        instr: Instruction,
    },
    BoxNode {
        x: usize,
        instr: Instruction,
        wy: usize,
    },
    Parallel(ParallelPlan),
}

struct ParallelPlan {
    x: usize,
    rx: usize,
    pad: usize,
    b0: Vec<PlanNode>,
    extra: Vec<(usize, Vec<PlanNode>)>,
}

fn calc_plan(
    left: &[NetworkElement],
    start_x: usize,
    right: &[NetworkElement],
    iw: usize,
    wy: usize,
    pad: usize,
) -> Plan {
    let mut nodes = Vec::new();
    let mut x = start_x;

    for e in left {
        let w = measure_elem(e, pad);
        let (node, _rows) = calc_node(e, x, wy, wy + 1, pad);
        nodes.push(node);
        x += w;
    }

    let rw = measure_series(right, pad);
    let rs = iw.saturating_sub(rw) + 1;
    let mut rx = rs;
    for e in right {
        let w = measure_elem(e, pad);
        let (node, _rows) = calc_node(e, rx, wy, wy + 1, pad);
        nodes.push(node);
        rx += w;
    }

    let lowest = node_bottom(&nodes).max(wy + 1);
    Plan {
        nodes,
        lowest_row: lowest,
        slot_pad: pad,
    }
}

fn node_bottom(nodes: &[PlanNode]) -> usize {
    nodes.iter().map(|n| node_height(n)).max().unwrap_or(0)
}

fn node_height(node: &PlanNode) -> usize {
    match node {
        PlanNode::Parallel(pp) => {
            if pp.extra.is_empty() {
                0
            } else {
                let last = pp.extra.last().unwrap();
                let last_wire = last.0 + 1;
                let nested_h = pp.b0.iter().map(node_height).max().unwrap_or(0);
                last_wire.max(nested_h) + 1
            }
        }
        PlanNode::BoxNode { wy, instr, .. } => wy + box_below(instr) + 1,
        _ => 0,
    }
}

fn calc_node(
    e: &NetworkElement,
    x: usize,
    wy: usize,
    extra: usize,
    slot_pad: usize,
) -> (PlanNode, usize) {
    match e {
        NetworkElement::Instr(instr) => {
            if is_box(instr) {
                let bl = box_below(instr);
                (
                    PlanNode::BoxNode {
                        x,
                        instr: instr.clone(),
                        wy,
                    },
                    bl,
                )
            } else {
                (
                    PlanNode::Instr {
                        x,
                        instr: instr.clone(),
                    },
                    0,
                )
            }
        }
        NetworkElement::Parallel(branches) => calc_parallel(branches, x, wy, extra, slot_pad),
    }
}

fn calc_parallel(
    branches: &[Vec<NetworkElement>],
    x: usize,
    wy: usize,
    extra_start: usize,
    slot_pad: usize,
) -> (PlanNode, usize) {
    if branches.is_empty() {
        return (
            PlanNode::Instr {
                x,
                instr: Instruction::Xic { tag: String::new() },
            },
            0,
        );
    }
    if branches.len() == 1 {
        let mut b0 = Vec::new();
        let mut cx = x + 1;
        let mut ex = extra_start;
        for e in &branches[0] {
            let (node, rows) = calc_node(e, cx, wy, ex, slot_pad);
            b0.push(node);
            cx += measure_elem(e, slot_pad);
            ex += rows;
        }
        return (
            PlanNode::Parallel(ParallelPlan {
                x,
                rx: cx,
                pad: 0,
                b0,
                extra: Vec::new(),
            }),
            ex.saturating_sub(extra_start),
        );
    }

    let widths: Vec<usize> = branches
        .iter()
        .map(|b| measure_series(b, slot_pad))
        .collect();
    let mut max_w = *widths.iter().max().unwrap_or(&0);
    for &w in &widths {
        max_w = max_w.max(w + 4);
    }
    let rx = x + max_w + 1;
    let pad = (max_w.saturating_sub(widths[0])) / 2;

    let mut b0 = Vec::new();
    let mut cx = x + 1 + pad;
    let mut nested_rows = 0usize;

    for e in &branches[0] {
        let (node, rows) = calc_node(e, cx, wy, extra_start + nested_rows, slot_pad);
        b0.push(node);
        cx += measure_elem(e, slot_pad);
        nested_rows = nested_rows.max(rows);
    }

    let mut b_row = extra_start + nested_rows;
    let mut extra_list = Vec::new();

    for b in branches.iter().skip(1) {
        let has_box = branch_has_box(b);
        let extra_pad = if has_box { 1 } else { 0 };
        let tag_r = b_row + extra_pad;
        let wire_r = tag_r + 1;
        let bw = measure_series(b, slot_pad);
        let p = (max_w.saturating_sub(bw)) / 2;
        let mut bn = Vec::new();
        let mut ec = x + 1 + p;
        for e in b {
            let (node, _) = calc_node(e, ec, wire_r, wire_r + 1, slot_pad);
            bn.push(node);
            ec += measure_elem(e, slot_pad);
        }
        extra_list.push((tag_r, bn));
        b_row = if has_box { wire_r + 4 } else { wire_r + 1 };
    }

    let max_extra_h = b_row.saturating_sub(extra_start.max(1));
    let total = nested_rows.max(max_extra_h);

    (
        PlanNode::Parallel(ParallelPlan {
            x,
            rx,
            pad,
            b0,
            extra: extra_list,
        }),
        total,
    )
}

fn render_plan(plan: &Plan, g: &mut Grid, defaults: Option<&TagDefaults>) -> usize {
    let mut lowest = WIRE;
    let sp = plan.slot_pad;
    for node in &plan.nodes {
        let lo = render_node(node, g, defaults, sp, WIRE);
        lowest = lowest.max(lo);
    }
    lowest
}

fn render_node(
    node: &PlanNode,
    g: &mut Grid,
    defaults: Option<&TagDefaults>,
    sp: usize,
    wy: usize,
) -> usize {
    match node {
        PlanNode::Instr { x, instr } => {
            let slot = slot_width(instr, sp);
            let s = sym(instr);
            let l = lab(instr);
            let sx = x + slot.saturating_sub(s.chars().count()) / 2;
            g.put_str(wy, sx, s);
            if !l.is_empty() {
                let lx = x + slot.saturating_sub(l.chars().count()) / 2;
                g.put_str(wy.saturating_sub(1), lx, &l);
            }
            wy
        }
        PlanNode::BoxNode { x, instr, wy } => render_box(instr, g, *x, *wy, defaults),
        PlanNode::Parallel(pp) => {
            let lowest = render_parallel(pp, g, defaults, sp, wy);
            lowest
        }
    }
}

fn render_parallel(
    pp: &ParallelPlan,
    g: &mut Grid,
    defaults: Option<&TagDefaults>,
    sp: usize,
    wy: usize,
) -> usize {
    let multi = !pp.extra.is_empty();
    if multi {
        g.put(wy, pp.x, '+');
        g.put(wy, pp.rx, '+');
    }

    for node in &pp.b0 {
        render_node(node, g, defaults, sp, wy);
    }

    for node in &pp.b0 {
        render_tags(node, g, wy.saturating_sub(1), sp);
    }

    let mut lowest = wy;
    for (tag_r, branch_nodes) in &pp.extra {
        let wire_r = tag_r + 1;
        g.ensure_rows(wire_r + 1);
        g.horiz(wire_r, pp.x + 1, pp.rx - 1, '-');
        g.put(*tag_r, pp.x, '|');
        g.put(*tag_r, pp.rx, '|');
        g.put(wire_r, pp.x, '+');
        g.put(wire_r, pp.rx, '+');

        for node in branch_nodes {
            render_node_at(node, g, wire_r, sp, defaults);
        }
        for node in branch_nodes {
            render_tags(node, g, *tag_r, sp);
        }
        lowest = wire_r;
    }

    if multi {
        let first_tag = wy + 1;
        let last_wire = pp.extra.last().map(|(t, _)| t + 1).unwrap_or(wy);
        for r in first_tag..=last_wire {
            if g.cells[r][pp.x] != '+' {
                g.put(r, pp.x, '|');
            }
            if g.cells[r][pp.rx] != '+' {
                g.put(r, pp.rx, '|');
            }
        }
    }

    lowest
}

fn render_node_at(
    node: &PlanNode,
    g: &mut Grid,
    row: usize,
    sp: usize,
    defaults: Option<&TagDefaults>,
) {
    match node {
        PlanNode::Instr { x, instr } => {
            if !is_box(instr) {
                let slot = slot_width(instr, sp);
                let s = sym(instr);
                let sx = x + slot.saturating_sub(s.chars().count()) / 2;
                g.put_str(row, sx, s);
            }
        }
        PlanNode::BoxNode { x, instr, .. } => {
            render_box(instr, g, *x, row, defaults);
        }
        PlanNode::Parallel(pp) => {
            render_parallel(pp, g, defaults, sp, row);
        }
    }
}

fn render_tags(node: &PlanNode, g: &mut Grid, row: usize, sp: usize) {
    match node {
        PlanNode::Instr { x, instr } => {
            if !is_box(instr) {
                let slot = slot_width(instr, sp);
                let l = lab(instr);
                if !l.is_empty() {
                    let lx = x + slot.saturating_sub(l.chars().count()) / 2;
                    g.put_str(row, lx, &l);
                }
            }
        }
        PlanNode::BoxNode { .. } => {}
        PlanNode::Parallel(pp) => {
            for node in &pp.b0 {
                render_tags(node, g, TAG, sp);
            }
        }
    }
}

fn slot_width(instr: &Instruction, pad: usize) -> usize {
    let s = sym(instr);
    let l = lab(instr);
    s.chars().count().max(l.chars().count()).max(3) + pad
}

fn measure_series(elements: &[NetworkElement], pad: usize) -> usize {
    elements.iter().map(|e| measure_elem(e, pad)).sum()
}

fn measure_elem(e: &NetworkElement, pad: usize) -> usize {
    match e {
        NetworkElement::Instr(i) => {
            if is_box(i) {
                BOX_W
            } else {
                slot_width(i, pad)
            }
        }
        NetworkElement::Parallel(branches) => {
            let widths: Vec<usize> = branches.iter().map(|b| measure_series(b, pad)).collect();
            let max_w = *widths.iter().max().unwrap_or(&0);
            let bpad = (max_w.saturating_sub(widths[0])) / 2;
            if bpad < 2 { widths[0] + 7 } else { max_w + 3 }
        }
    }
}

fn render_box(
    instr: &Instruction,
    g: &mut Grid,
    x: usize,
    wy: usize,
    defaults: Option<&TagDefaults>,
) -> usize {
    let (kind, tag, fields) = box_parts(instr, defaults);
    let ib = BOX_W - 2;

    g.put_str(wy.saturating_sub(2), x, &format!("+{:-^w$}+", "", w = ib));
    g.put_str(wy.saturating_sub(1), x, &format!("|{:^w$}|", kind, w = ib));
    g.put_str(wy, x, &format!("| {:<w$}|", tag, w = ib - 1));

    for (i, f) in fields.iter().enumerate() {
        g.put_str(wy + 1 + i, x, &format!("| {:<w$}|", f, w = ib - 1));
    }

    let br = wy + 1 + fields.len();
    g.put_str(br, x, &format!("+{:-^w$}+", "", w = ib));
    br + 1
}

fn box_parts(instr: &Instruction, defaults: Option<&TagDefaults>) -> (String, String, Vec<String>) {
    match instr {
        Instruction::Ton { tag }
        | Instruction::Tof { tag }
        | Instruction::Rto { tag }
        | Instruction::Ctu { tag }
        | Instruction::Ctd { tag } => {
            let kind = match instr {
                Instruction::Ton { .. } => "TON",
                Instruction::Tof { .. } => "TOF",
                Instruction::Rto { .. } => "RTO",
                Instruction::Ctu { .. } => "CTU",
                Instruction::Ctd { .. } => "CTD",
                _ => unreachable!(),
            };
            let fw = BOX_W - 3;
            let pre = fmt_box_param("Pre", "PRE", tag, defaults, fw);
            let acc = fmt_box_param("Acc", "ACC", tag, defaults, fw);
            (kind.to_string(), tag.clone(), vec![pre, acc])
        }
        Instruction::Res { tag } => (
            "RES".to_string(),
            tag.clone(),
            vec!["IN         ".into(), "Reset      ".into()],
        ),
        Instruction::Limit { tag, low, high } => (
            "LIMIT".to_string(),
            tag.clone(),
            vec![
                "IN         ".into(),
                format!("Low {:<10}", low),
                format!("High {:<10}", high),
            ],
        ),
        _ => unreachable!(),
    }
}

fn fmt_box_param(
    label: &str,
    key: &str,
    tag: &str,
    defaults: Option<&TagDefaults>,
    fw: usize,
) -> String {
    let val = defaults
        .and_then(|d| d.get(tag))
        .and_then(|p| p.get(key))
        .map(|v| v.as_str())
        .unwrap_or("");
    if val.is_empty() {
        format!("{:<fw$}", label)
    } else {
        format!("{:<4}{:>w$}", label, val, w = fw - 4)
    }
}

fn is_box(i: &Instruction) -> bool {
    matches!(
        i,
        Instruction::Ton { .. }
            | Instruction::Tof { .. }
            | Instruction::Rto { .. }
            | Instruction::Ctu { .. }
            | Instruction::Ctd { .. }
            | Instruction::Res { .. }
            | Instruction::Limit { .. }
    )
}

fn box_below(instr: &Instruction) -> usize {
    1 + match instr {
        Instruction::Limit { .. } => 3,
        _ if is_box(instr) => 2,
        _ => 0,
    }
}

fn is_out(i: &Instruction) -> bool {
    matches!(
        i,
        Instruction::Ote { .. } | Instruction::Otl { .. } | Instruction::Otu { .. }
    )
}

fn sym(i: &Instruction) -> &'static str {
    match i {
        Instruction::Xic { .. } => "[ ]",
        Instruction::Xio { .. } => "[/]",
        Instruction::Ote { .. } => "( )",
        Instruction::Otl { .. } => "(L)",
        Instruction::Otu { .. } => "(U)",
        Instruction::Ons { .. } => "[O]",
        Instruction::Eq { .. } => "[==]",
        Instruction::Ne { .. } => "[><]",
        Instruction::Gt { .. } => "[>]",
        Instruction::Ge { .. } => "[>=]",
        Instruction::Lt { .. } => "[<]",
        Instruction::Le { .. } => "[<=]",
        _ => "",
    }
}

fn lab(i: &Instruction) -> String {
    match i {
        Instruction::Xic { tag }
        | Instruction::Xio { tag }
        | Instruction::Ote { tag }
        | Instruction::Otl { tag }
        | Instruction::Otu { tag }
        | Instruction::Ons { tag } => tag.clone(),
        Instruction::Eq { tag_a, tag_b }
        | Instruction::Ne { tag_a, tag_b }
        | Instruction::Gt { tag_a, tag_b }
        | Instruction::Ge { tag_a, tag_b }
        | Instruction::Lt { tag_a, tag_b }
        | Instruction::Le { tag_a, tag_b } => format!("{tag_a}, {tag_b}"),
        _ => String::new(),
    }
}
