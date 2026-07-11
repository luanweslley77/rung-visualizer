use layout::{ElementKind, LayoutNetwork, LayoutResult};
use std::fmt::Write;

#[derive(Debug, Clone)]
pub struct TagInfo {
    pub name: String,
    pub data_type: String,
    pub default_value: Option<String>,
}

pub fn render_html(
    layout: &LayoutResult,
    name: &str,
    description: &str,
    inputs: &[TagInfo],
    outputs: &[TagInfo],
    locals: &[TagInfo],
) -> String {
    let svg = render_svg(layout);
    let mut html = String::new();

    html.push_str("<!DOCTYPE html>\n");
    let _ = write!(html, r#"<html lang="pt-BR">"#);
    html.push_str("<head>");
    let _ = write!(html, r#"<meta charset="UTF-8"/>"#);
    let _ = write!(
        html,
        r#"<meta name="viewport" content="width=device-width, initial-scale=1.0"/>"#
    );
    let _ = write!(html, r#"<title>{name}</title>"#);
    html.push_str(PAGE_CSS);
    html.push_str("</head><body>");
    let _ = write!(html, r#"<div id="app">"#);

    let _ = write!(html, r#"<div class="breadcrumb">{name}</div>"#);
    html.push_str(r#"<div class="toolbar">"#);
    html.push_str(r#"<button class="toggle-btn active" onclick="toggle('nome')">📄 Nome</button>"#);
    html.push_str(
        r#"<button class="toggle-btn active" onclick="toggle('descricao')">📝 Descrição</button>"#,
    );
    html.push_str(r#"<button class="toggle-btn active" onclick="toggle('tags')">🏷️ Tags</button>"#);
    html.push_str("</div>");

    let _ = write!(
        html,
        r#"<div id="nome" class="section"><div class="section-title">Nome</div><div class="section-content">{name}</div></div>"#
    );
    let desc_escaped = description
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let _ = write!(
        html,
        r#"<div id="descricao" class="section"><div class="section-title">Descrição</div><div class="section-content">{desc_escaped}</div></div>"#
    );

    html.push_str(r#"<div id="tags" class="section"><div class="section-title">Tags</div><div class="section-content">"#);
    render_tag_group(&mut html, "INPUT", inputs);
    render_tag_group(&mut html, "OUTPUT", outputs);
    render_tag_group(&mut html, "LOCAL", locals);
    html.push_str("</div></div>");

    html.push_str(
        r#"<div id="ladder" class="section ladder-section"><div class="section-title">Diagrama Ladder</div><div class="ladder-container">"#,
    );
    html.push_str(&svg);
    html.push_str("</div></div>");

    html.push_str("</div>");
    html.push_str(TOGGLE_JS);
    html.push_str("</body></html>");
    html
}

fn render_tag_group(html: &mut String, group_name: &str, tags: &[TagInfo]) {
    if tags.is_empty() {
        return;
    }
    let _ = write!(
        html,
        r#"<table class="tag-table"><caption>{group_name}</caption><tr><th>Nome</th><th>Tipo</th><th>Valor Padrão</th></tr>"#
    );
    for tag in tags {
        let dv = tag.default_value.as_deref().unwrap_or("-");
        let _ = write!(
            html,
            r#"<tr><td>{name}</td><td>{dt}</td><td>{dv}</td></tr>"#,
            name = tag.name,
            dt = tag.data_type,
            dv = dv
        );
    }
    html.push_str("</table>");
}

const PAGE_CSS: &str = r#"<style>
*{margin:0;padding:0;box-sizing:border-box}
body{font-family:system-ui,sans-serif;background:#f5f5f5;color:#222}
#app{max-width:1200px;margin:0 auto;padding:16px}
.breadcrumb{font-size:20px;font-weight:700;padding:12px 0;border-bottom:2px solid #0047AB;margin-bottom:12px}
.toolbar{display:flex;gap:8px;margin-bottom:12px}
.toggle-btn{font-size:13px;padding:6px 14px;border-radius:4px;border:1.5px solid #0047AB;background:#fff;color:#0047AB;cursor:pointer}
.toggle-btn.active{background:#0047AB;color:#fff}
.toggle-btn:hover{opacity:0.8}
.section{background:#fff;border-radius:6px;border:1px solid #ddd;margin-bottom:12px;overflow:hidden}
.section-title{font-size:14px;font-weight:600;padding:10px 14px;background:#fafafa;border-bottom:1px solid #eee}
.section-content{padding:14px;font-size:14px;line-height:1.5;white-space:pre-wrap}
.ladder-section .section-title{background:#eef4ff}
.ladder-container{width:100%;overflow:auto;padding:8px;min-height:200px}
.ladder-container svg{display:block}
.tag-table{border-collapse:collapse;width:100%;margin-bottom:12px;font-size:13px}
.tag-table:last-child{margin-bottom:0}
.tag-table caption{font-weight:600;text-align:left;padding:6px 0;font-size:14px}
.tag-table th,.tag-table td{border:1px solid #ddd;padding:5px 10px;text-align:left}
.tag-table th{background:#f0f0f0}
</style>"#;

const TOGGLE_JS: &str = r#"<script>
function toggle(id){var e=document.getElementById(id);var b=event&&event.target;
if(!e)return;if(e.style.display==='none'){e.style.display='';b&&b.classList.add('active')}
else{e.style.display='none';b&&b.classList.remove('active')}}
</script>"#;

pub fn render_svg(layout: &LayoutResult) -> String {
    render_svg_impl(layout, true)
}

pub fn render_svg_static(layout: &LayoutResult) -> String {
    render_svg_impl(layout, false)
}

fn render_svg_impl(layout: &LayoutResult, interactive: bool) -> String {
    let mut svg = String::new();

    let total_width = layout.networks.iter().map(|n| n.width).fold(0.0, f64::max);
    let total_height: f64 = layout.networks.iter().map(|n| n.height).sum();
    let padding = 20.0;
    let view_w = total_width + padding * 2.0;
    let view_h = total_height + padding * 2.0;

    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {view_w} {view_h}" width="100%" height="100%">"#
    );

    svg.push_str(INTERNAL_CSS);
    svg.push_str(r#"<g id="ladder-content">"#);

    let mut y_offset = padding;
    for network in &layout.networks {
        render_network(network, &mut svg, y_offset);
        y_offset += network.height;
    }

    svg.push_str("</g>");

    if interactive {
        svg.push_str(ZOOM_PAN_JS);
    }

    svg.push_str("</svg>");
    svg
}

const INTERNAL_CSS: &str = r#"<style>
.power-rail-left{stroke:#0047AB;stroke-width:3}
.power-rail-right{stroke:#000;stroke-width:2}
.wire-h{stroke:#000;stroke-width:2;fill:none}
.wire-v{stroke:#000;stroke-width:2;fill:none}
.contact-circle{fill:#fff;stroke:#000;stroke-width:1.5}
.contact-line{stroke:#000;stroke-width:2;fill:none}
.contact-slash{stroke:#000;stroke-width:2.5}
.coil-paren{fill:none;stroke:#000;stroke-width:2}
.coil-text{font-family:monospace;font-size:11px;text-anchor:middle;fill:#000}
.block{fill:#fff;stroke:#000;stroke-width:1.5;rx:3;ry:3}
.block-title{font-family:monospace;font-size:10px;text-anchor:middle;font-weight:bold;fill:#000}
.block-label{font-family:monospace;font-size:9px;text-anchor:start;fill:#333}
.tag-text{font-family:monospace;font-size:11px;text-anchor:middle;fill:#333}
.compare-symbol{font-family:monospace;font-size:14px;text-anchor:middle;fill:#000}
.junction{fill:#000}
</style>"#;

const ZOOM_PAN_JS: &str = r#"<script>
(function(){var g=document.getElementById("ladder-content");if(!g)return;
var s=1,tx=0,ty=0,d=0,mx,my,stx,sty;
g.parentElement.addEventListener("wheel",function(e){e.preventDefault();
var n=e.deltaY>0?-0.1:0.1;s=Math.max(0.5,Math.min(2,s+n));
g.setAttribute("transform","translate("+tx+","+ty+") scale("+s+")");});
g.parentElement.addEventListener("mousedown",function(e){d=1;mx=e.clientX;my=e.clientY;stx=tx;sty=ty;});
window.addEventListener("mousemove",function(e){if(!d)return;
tx=stx+(e.clientX-mx)/s;ty=sty+(e.clientY-my)/s;
g.setAttribute("transform","translate("+tx+","+ty+") scale("+s+")");});
window.addEventListener("mouseup",function(){d=0;});})();
</script>"#;

fn render_network(network: &LayoutNetwork, svg: &mut String, y_offset: f64) {
    for elem in &network.elements {
        let x = elem.x;
        let y = elem.y + y_offset;
        let w = elem.width;
        let h = elem.height;

        match &elem.kind {
            ElementKind::PowerRailLeft => {
                let y1 = y_offset;
                let y2 = y_offset + network.height;
                let _ = write!(
                    svg,
                    r#"<line x1="{x}" y1="{y1}" x2="{x}" y2="{y2}" class="power-rail-left"/>"#
                );
            }
            ElementKind::PowerRailRight => {
                let y1 = y_offset;
                let y2 = y_offset + network.height;
                let _ = write!(
                    svg,
                    r#"<line x1="{x}" y1="{y1}" x2="{x}" y2="{y2}" class="power-rail-right"/>"#
                );
            }
            ElementKind::WireHorizontal => {
                let x1 = x;
                let x2 = x + w;
                let cy = y;
                let _ = write!(
                    svg,
                    r#"<line x1="{x1}" y1="{cy}" x2="{x2}" y2="{cy}" class="wire-h"/>"#
                );
            }
            ElementKind::WireVertical => {
                let y1 = y;
                let y2 = y + h;
                let _ = write!(
                    svg,
                    r#"<line x1="{x}" y1="{y1}" x2="{x}" y2="{y2}" class="wire-v"/>"#
                );
            }
            ElementKind::WireJunction => {
                let _ = write!(
                    svg,
                    r#"<circle cx="{x}" cy="{y}" r="2.5" class="junction"/>"#
                );
            }
            kind => {
                render_symbol(svg, kind, x, y, w, h, &elem.tag);
            }
        }
    }
}

fn render_symbol(svg: &mut String, kind: &ElementKind, x: f64, y: f64, w: f64, h: f64, tag: &str) {
    match kind {
        ElementKind::Xic => render_xic(svg, x, y, w, h, tag),
        ElementKind::Xio => render_xio(svg, x, y, w, h, tag),
        ElementKind::Ote => render_ote(svg, x, y, w, h, tag),
        ElementKind::Otl => render_otl(svg, x, y, w, h, tag),
        ElementKind::Otu => render_otu(svg, x, y, w, h, tag),
        ElementKind::Ons => render_ons(svg, x, y, w, h, tag),
        ElementKind::Ton => render_timer(svg, x, y, w, h, "TON", tag),
        ElementKind::Tof => render_timer(svg, x, y, w, h, "TOF", tag),
        ElementKind::Rto => render_timer(svg, x, y, w, h, "RTO", tag),
        ElementKind::Ctu => render_counter(svg, x, y, w, h, "CTU", tag),
        ElementKind::Ctd => render_counter(svg, x, y, w, h, "CTD", tag),
        ElementKind::Res => render_res(svg, x, y, w, h, tag),
        ElementKind::Eq => render_compare(svg, x, y, w, h, "==", tag),
        ElementKind::Ne => render_compare(svg, x, y, w, h, "\u{2260}", tag),
        ElementKind::Gt => render_compare(svg, x, y, w, h, ">", tag),
        ElementKind::Ge => render_compare(svg, x, y, w, h, "\u{2265}", tag),
        ElementKind::Lt => render_compare(svg, x, y, w, h, "<", tag),
        ElementKind::Le => render_compare(svg, x, y, w, h, "\u{2264}", tag),
        ElementKind::Limit => render_limit(svg, x, y, w, h, tag),
        _ => {}
    }
}

fn render_xic(svg: &mut String, x: f64, y: f64, w: f64, h: f64, tag: &str) {
    let cy = y + h / 2.0;
    let lx = x + 8.0;
    let rx = x + w - 8.0;
    let r = 4.0;

    let _ = write!(
        svg,
        r#"<circle cx="{lx}" cy="{cy}" r="{r}" class="contact-circle"/>"#
    );
    let _ = write!(
        svg,
        r#"<circle cx="{rx}" cy="{cy}" r="{r}" class="contact-circle"/>"#
    );
    let l1 = lx + r;
    let l2 = rx - r;
    let _ = write!(
        svg,
        r#"<line x1="{l1}" y1="{cy}" x2="{l2}" y2="{cy}" class="contact-line"/>"#
    );
    if !tag.is_empty() {
        let mx = x + w / 2.0;
        let ty = y + h + 12.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty}" class="tag-text">{tag}</text>"#
        );
    }
}

fn render_xio(svg: &mut String, x: f64, y: f64, w: f64, h: f64, tag: &str) {
    let cy = y + h / 2.0;
    let lx = x + 8.0;
    let rx = x + w - 8.0;
    let r = 4.0;

    let _ = write!(
        svg,
        r#"<circle cx="{lx}" cy="{cy}" r="{r}" class="contact-circle"/>"#
    );
    let _ = write!(
        svg,
        r#"<circle cx="{rx}" cy="{cy}" r="{r}" class="contact-circle"/>"#
    );
    let l1 = lx + r;
    let l2 = rx - r;
    let _ = write!(
        svg,
        r#"<line x1="{l1}" y1="{cy}" x2="{l2}" y2="{cy}" class="contact-line"/>"#
    );
    let sx1 = rx - 3.0;
    let sy1 = y + 5.0;
    let sx2 = rx + 3.0;
    let sy2 = y + h - 5.0;
    let _ = write!(
        svg,
        r#"<line x1="{sx1}" y1="{sy1}" x2="{sx2}" y2="{sy2}" class="contact-slash"/>"#
    );
    if !tag.is_empty() {
        let mx = x + w / 2.0;
        let ty = y + h + 12.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty}" class="tag-text">{tag}</text>"#
        );
    }
}

fn render_ote(svg: &mut String, x: f64, y: f64, w: f64, h: f64, tag: &str) {
    let cy = y + h / 2.0;
    let pr = 6.0;
    let lx = x + 8.0;
    let rx = x + w - 8.0;

    let lxa = lx;
    let lya = cy - pr;
    let lxb = lx;
    let lyb = cy + pr;
    let _ = write!(
        svg,
        r#"<path d="M{lxa},{lya} A {pr} {pr} 0 0 0 {lxb},{lyb}" class="coil-paren"/>"#
    );
    let rxa = rx;
    let rya = cy - pr;
    let rxb = rx;
    let ryb = cy + pr;
    let _ = write!(
        svg,
        r#"<path d="M{rxa},{rya} A {pr} {pr} 0 0 1 {rxb},{ryb}" class="coil-paren"/>"#
    );
    let lxc = lx + 1.0;
    let rxc = rx - 1.0;
    let _ = write!(
        svg,
        r#"<line x1="{lxc}" y1="{cy}" x2="{rxc}" y2="{cy}" class="contact-line"/>"#
    );
    if !tag.is_empty() {
        let mx = x + w / 2.0;
        let ty = y + h + 12.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty}" class="tag-text">{tag}</text>"#
        );
    }
}

fn render_otl(svg: &mut String, x: f64, y: f64, w: f64, h: f64, tag: &str) {
    let cy = y + h / 2.0;
    let pr = 6.0;
    let lx = x + 8.0;
    let rx = x + w - 8.0;

    let _ = write!(
        svg,
        r#"<path d="M{lx},{lya} A {pr} {pr} 0 0 0 {lx},{lyb}" class="coil-paren"/>"#,
        lya = cy - pr,
        lyb = cy + pr
    );
    let _ = write!(
        svg,
        r#"<path d="M{rx},{rya} A {pr} {pr} 0 0 1 {rx},{ryb}" class="coil-paren"/>"#,
        rya = cy - pr,
        ryb = cy + pr
    );
    let lxc = lx + 1.0;
    let rxc = rx - 1.0;
    let _ = write!(
        svg,
        r#"<line x1="{lxc}" y1="{cy}" x2="{rxc}" y2="{cy}" class="contact-line"/>"#
    );
    let mx = x + w / 2.0;
    let _ = write!(
        svg,
        r#"<text x="{mx}" y="{cy_adj}" class="coil-text">L</text>"#,
        cy_adj = cy + 4.0
    );
    if !tag.is_empty() {
        let ty = y + h + 12.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty}" class="tag-text">{tag}</text>"#
        );
    }
}

fn render_otu(svg: &mut String, x: f64, y: f64, w: f64, h: f64, tag: &str) {
    let cy = y + h / 2.0;
    let pr = 6.0;
    let lx = x + 8.0;
    let rx = x + w - 8.0;

    let _ = write!(
        svg,
        r#"<path d="M{lx},{lya} A {pr} {pr} 0 0 0 {lx},{lyb}" class="coil-paren"/>"#,
        lya = cy - pr,
        lyb = cy + pr
    );
    let _ = write!(
        svg,
        r#"<path d="M{rx},{rya} A {pr} {pr} 0 0 1 {rx},{ryb}" class="coil-paren"/>"#,
        rya = cy - pr,
        ryb = cy + pr
    );
    let lxc = lx + 1.0;
    let rxc = rx - 1.0;
    let _ = write!(
        svg,
        r#"<line x1="{lxc}" y1="{cy}" x2="{rxc}" y2="{cy}" class="contact-line"/>"#
    );
    let mx = x + w / 2.0;
    let _ = write!(
        svg,
        r#"<text x="{mx}" y="{cy_adj}" class="coil-text">U</text>"#,
        cy_adj = cy + 4.0
    );
    if !tag.is_empty() {
        let ty = y + h + 12.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty}" class="tag-text">{tag}</text>"#
        );
    }
}

fn render_ons(svg: &mut String, x: f64, y: f64, w: f64, h: f64, tag: &str) {
    let cy = y + h / 2.0;
    let lx = x + 6.0;
    let rx = x + w - 6.0;
    let y1 = y + 4.0;
    let y2 = y + h - 4.0;

    let _ = write!(
        svg,
        r#"<line x1="{lx}" y1="{y1}" x2="{lx}" y2="{y2}" class="contact-line"/>"#
    );
    let _ = write!(
        svg,
        r#"<line x1="{rx}" y1="{y1}" x2="{rx}" y2="{y2}" class="contact-line"/>"#
    );
    let _ = write!(
        svg,
        r#"<line x1="{lx}" y1="{cy}" x2="{rx}" y2="{cy}" class="contact-line"/>"#
    );
    let mx = x + w / 2.0;
    let _ = write!(
        svg,
        r#"<text x="{mx}" y="{cy_adj}" class="coil-text">ONS</text>"#,
        cy_adj = cy + 4.0
    );
    if !tag.is_empty() {
        let ty = y + h + 12.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty}" class="tag-text">{tag}</text>"#
        );
    }
}

fn render_timer(svg: &mut String, x: f64, y: f64, w: f64, h: f64, name: &str, tag: &str) {
    let _ = write!(
        svg,
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" class="block"/>"#
    );
    let mx = x + w / 2.0;
    let ty = y + 16.0;
    let _ = write!(
        svg,
        r#"<text x="{mx}" y="{ty}" class="block-title">{name}</text>"#
    );
    let lx = x + 6.0;
    let _ = write!(
        svg,
        r#"<text x="{lx}" y="{ly1}" class="block-label">EN</text>"#,
        ly1 = y + 32.0
    );
    let _ = write!(
        svg,
        r#"<text x="{lx}" y="{ly2}" class="block-label">DN</text>"#,
        ly2 = y + 44.0
    );
    let _ = write!(
        svg,
        r#"<text x="{lx}" y="{ly3}" class="block-label">TT</text>"#,
        ly3 = y + 56.0
    );
    if !tag.is_empty() {
        let ty2 = y + h + 14.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty2}" class="tag-text">{tag}</text>"#
        );
    }
}

fn render_counter(svg: &mut String, x: f64, y: f64, w: f64, h: f64, name: &str, tag: &str) {
    let _ = write!(
        svg,
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" class="block"/>"#
    );
    let mx = x + w / 2.0;
    let ty = y + 16.0;
    let _ = write!(
        svg,
        r#"<text x="{mx}" y="{ty}" class="block-title">{name}</text>"#
    );
    let lx = x + 6.0;
    let _ = write!(
        svg,
        r#"<text x="{lx}" y="{ly1}" class="block-label">CU</text>"#,
        ly1 = y + 32.0
    );
    let _ = write!(
        svg,
        r#"<text x="{lx}" y="{ly2}" class="block-label">CD</text>"#,
        ly2 = y + 44.0
    );
    let _ = write!(
        svg,
        r#"<text x="{lx}" y="{ly3}" class="block-label">DN</text>"#,
        ly3 = y + 56.0
    );
    if !tag.is_empty() {
        let ty2 = y + h + 14.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty2}" class="tag-text">{tag}</text>"#
        );
    }
}

fn render_res(svg: &mut String, x: f64, y: f64, w: f64, h: f64, tag: &str) {
    let cy = y + h / 2.0;
    let pr = 6.0;
    let lx = x + 8.0;
    let rx = x + w - 8.0;

    let _ = write!(
        svg,
        r#"<path d="M{lx},{lya} A {pr} {pr} 0 0 0 {lx},{lyb}" class="coil-paren"/>"#,
        lya = cy - pr,
        lyb = cy + pr
    );
    let _ = write!(
        svg,
        r#"<path d="M{rx},{rya} A {pr} {pr} 0 0 1 {rx},{ryb}" class="coil-paren"/>"#,
        rya = cy - pr,
        ryb = cy + pr
    );
    let lxc = lx + 1.0;
    let rxc = rx - 1.0;
    let _ = write!(
        svg,
        r#"<line x1="{lxc}" y1="{cy}" x2="{rxc}" y2="{cy}" class="contact-line"/>"#
    );
    let mx = x + w / 2.0;
    let _ = write!(
        svg,
        r#"<text x="{mx}" y="{cy_adj}" class="coil-text">RES</text>"#,
        cy_adj = cy + 4.0
    );
    if !tag.is_empty() {
        let ty = y + h + 12.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty}" class="tag-text">{tag}</text>"#
        );
    }
}

fn render_compare(svg: &mut String, x: f64, y: f64, w: f64, h: f64, op: &str, tag: &str) {
    let _ = write!(
        svg,
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" class="block"/>"#
    );
    let mx = x + w / 2.0;
    let cy = y + h / 2.0;
    let cy_adj = cy + 5.0;
    let _ = write!(
        svg,
        r#"<text x="{mx}" y="{cy_adj}" class="compare-symbol">{op}</text>"#
    );
    if !tag.is_empty() {
        let ty = y + h + 14.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty}" class="tag-text">{tag}</text>"#
        );
    }
}

fn render_limit(svg: &mut String, x: f64, y: f64, w: f64, h: f64, tag: &str) {
    let _ = write!(
        svg,
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" class="block"/>"#
    );
    let mx = x + w / 2.0;
    let cy = y + h / 2.0;
    let cy_adj = cy + 5.0;
    let _ = write!(
        svg,
        r#"<text x="{mx}" y="{cy_adj}" class="block-title">LIMIT</text>"#
    );
    if !tag.is_empty() {
        let ty = y + h + 14.0;
        let _ = write!(
            svg,
            r#"<text x="{mx}" y="{ty}" class="tag-text">{tag}</text>"#
        );
    }
}
