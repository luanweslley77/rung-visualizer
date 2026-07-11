use ascii::AsciiGrid;
use std::fmt::Write;

#[derive(Debug, Clone)]
pub struct TagInfo {
    pub name: String,
    pub data_type: String,
    pub default_value: Option<String>,
}

pub fn render_html(
    grid: &AsciiGrid,
    name: &str,
    description: &str,
    inputs: &[TagInfo],
    outputs: &[TagInfo],
    locals: &[TagInfo],
) -> String {
    let svg = render_svg(grid);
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
.ascii-rail{fill:#0047AB}
.ascii-junction{fill:#d32f2f}
.ascii-text{fill:#222}
</style>"#;

const TOGGLE_JS: &str = r#"<script>
function toggle(id){var e=document.getElementById(id);var b=event&&event.target;
if(!e)return;if(e.style.display==='none'){e.style.display='';b&&b.classList.add('active')}
else{e.style.display='none';b&&b.classList.remove('active')}}
</script>"#;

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

pub fn render_svg(grid: &AsciiGrid) -> String {
    let cell_w = 8.0;
    let line_h = 18.0;
    let padding = 20.0;
    let mut svg = String::new();

    let mut total_h = 0.0;
    let mut max_w = 0.0;
    for net in &grid.networks {
        if net.lines.is_empty() {
            continue;
        }
        let w = net.lines[0].len() as f64 * cell_w;
        let h = net.lines.len() as f64 * line_h;
        if w > max_w {
            max_w = w;
        }
        total_h += h + line_h;
    }

    let view_w = max_w + padding * 2.0;
    let view_h = total_h + padding * 2.0;

    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {view_w} {view_h}" width="100%" height="100%">"#
    );
    svg.push_str(
        r#"<style>
.l{font-family:monospace;font-size:13px;white-space:pre}
.lr{fill:#0047AB}
.lj{fill:#d32f2f}
.lt{fill:#222}
</style>"#,
    );
    svg.push_str(r#"<g id="ladder-content">"#);

    let mut y_offset = padding;
    for net in &grid.networks {
        for line in &net.lines {
            let y = y_offset;
            let _ = write!(svg, r#"<text class="l" x="{px}" y="{y}">"#, px = padding);
            let mut buf = String::new();
            let mut cur_cls = "";
            for c in line.chars() {
                let cls = match c {
                    '|' => "lr",
                    '+' => "lj",
                    _ => "lt",
                };
                if cls != cur_cls && !buf.is_empty() {
                    let _ = write!(svg, r#"<tspan class="{cur_cls}">{buf}</tspan>"#);
                    buf.clear();
                }
                cur_cls = cls;
                buf.push(c);
            }
            if !buf.is_empty() {
                let _ = write!(svg, r#"<tspan class="{cur_cls}">{buf}</tspan>"#);
            }
            svg.push_str("</text>");
            y_offset += line_h;
        }
        y_offset += line_h;
    }

    svg.push_str("</g>");
    svg.push_str(ZOOM_PAN_JS);
    svg.push_str("</svg>");
    svg
}
