//! Word-Export (.docx): Markdown des Pads in ein OOXML-Dokument.
//!
//! Neutraler Grundstil ohne Einrichtung: Fließtext und Überschriften in einer Schrift, keine
//! Akzentfarbe, kein Logo. Schrift, Akzentfarbe und Logo kommen zur Laufzeit aus dem Theme;
//! `web.rs` reicht sie als `Stil` herein. Damit bleibt, was eine Einrichtung ausmacht, im
//! Theme und nicht im Code.
//!
//! Die .docx wird ohne fremde Bibliotheken geschrieben: OOXML als Zeichenketten, verpackt in
//! ein ZIP mit STORE-Methode (keine Kompression) und selbst gerechnetem CRC32. Word öffnet das.

/// Gestaltung, die der Aufrufer aus dem Theme zusammenstellt (neutral ohne Theme).
pub struct Stil {
    /// Fließtext-Schrift (z. B. „Arial“).
    pub schrift: String,
    /// Überschriften-Schrift; leer heißt „wie Fließtext“.
    pub ueberschrift: String,
    /// Akzentfarbe `#rrggbb`, für Überschriften, Tabellenkopf und Masthead-Linie.
    pub akzent: Option<String>,
    /// Logo als PNG für den Kopf (Masthead).
    pub logo: Option<Vec<u8>>,
    /// Logo-Masthead mit Akzentlinie auf der ersten Seite.
    pub masthead: bool,
    /// Titel für die Metadaten.
    pub titel: String,
}

impl Default for Stil {
    fn default() -> Self {
        Stil {
            schrift: "Arial".into(),
            ueberschrift: String::new(),
            akzent: None,
            logo: None,
            masthead: false,
            titel: "Pad".into(),
        }
    }
}

// ---------------------------------------------------------------------------
// Markdown → Blöcke
// ---------------------------------------------------------------------------

struct Run {
    text: String,
    bold: bool,
    italic: bool,
    strike: bool,
    underline: bool,
    code: bool,
    link: bool,
}

impl Run {
    fn leer() -> Run { Run { text: String::new(), bold: false, italic: false, strike: false, underline: false, code: false, link: false } }
}

enum Blk {
    Para(Vec<Run>),
    Heading(u8, Vec<Run>),
    List { ordered: bool, items: Vec<Vec<Run>> },
    Code(String),
    Table { header: bool, rows: Vec<Vec<String>> },
    Rule,
    Quote(Vec<Blk>),
    PageBreak,
}

/// Inline-Markdown einer Zeile in Läufe zerlegen (fett, kursiv, Code, durchgestrichen,
/// unterstrichen, Links). Byte-genau über `str::find`, damit Umlaute und Emoji erhalten bleiben.
fn runs_inline(s: &str) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut cur = Run::leer();
    let mut i = 0;
    let n = s.len();
    let push = |cur: &mut Run, runs: &mut Vec<Run>| {
        if !cur.text.is_empty() {
            runs.push(std::mem::replace(cur, Run::leer()));
        }
    };
    while i < n {
        let rest = &s[i..];
        if rest.starts_with("**") {
            if let Some(r) = s[i + 2..].find("**") { let e = i + 2 + r; push(&mut cur, &mut runs); cur.bold = true; cur.text = s[i + 2..e].to_string(); push(&mut cur, &mut runs); i = e + 2; continue; }
        }
        if rest.starts_with("~~") {
            if let Some(r) = s[i + 2..].find("~~") { let e = i + 2 + r; push(&mut cur, &mut runs); cur.strike = true; cur.text = s[i + 2..e].to_string(); push(&mut cur, &mut runs); i = e + 2; continue; }
        }
        if rest.starts_with('*') {
            if let Some(r) = s[i + 1..].find('*') { let e = i + 1 + r; push(&mut cur, &mut runs); cur.italic = true; cur.text = s[i + 1..e].to_string(); push(&mut cur, &mut runs); i = e + 1; continue; }
        }
        if rest.starts_with('`') {
            if let Some(r) = s[i + 1..].find('`') { let e = i + 1 + r; push(&mut cur, &mut runs); cur.code = true; cur.text = s[i + 1..e].to_string(); push(&mut cur, &mut runs); i = e + 1; continue; }
        }
        if rest.starts_with("<u>") {
            if let Some(r) = s[i + 3..].find("</u>") { let e = i + 3 + r; push(&mut cur, &mut runs); cur.underline = true; cur.text = s[i + 3..e].to_string(); push(&mut cur, &mut runs); i = e + 4; continue; }
        }
        if rest.starts_with('[') {
            if let Some(r) = s[i + 1..].find(']') {
                let close = i + 1 + r;
                if s[close + 1..].starts_with('(') {
                    if let Some(p) = s[close + 2..].find(')') {
                        let pe = close + 2 + p;
                        push(&mut cur, &mut runs);
                        cur.link = true;
                        cur.text = s[i + 1..close].to_string();
                        push(&mut cur, &mut runs);
                        i = pe + 1;
                        continue;
                    }
                }
            }
        }
        let ch = rest.chars().next().unwrap();
        cur.text.push(ch);
        i += ch.len_utf8();
    }
    push(&mut cur, &mut runs);
    runs
}

/// Markdown in Blöcke zerlegen. Zeilenweise; ein Absatz endet an einer Leerzeile.
fn parse_markdown(md: &str) -> Vec<Blk> {
    let lines: Vec<&str> = md.lines().collect();
    let mut blocks: Vec<Blk> = Vec::new();
    let mut i = 0;
    let n = lines.len();
    while i < n {
        let line = lines[i];
        let t = line.trim();
        if t.is_empty() { i += 1; continue; }

        if t == "<!-- Seitenumbruch -->" { blocks.push(Blk::PageBreak); i += 1; continue; }
        if t == "---" || t == "***" || t == "___" { blocks.push(Blk::Rule); i += 1; continue; }
        if line.starts_with("```") {
            let mut code = String::new();
            i += 1;
            while i < n && !lines[i].trim_start().starts_with("```") {
                if !code.is_empty() { code.push('\n'); }
                code.push_str(lines[i]);
                i += 1;
            }
            i += 1;
            blocks.push(Blk::Code(code));
            continue;
        }
        if let Some(rest) = t.strip_prefix('#') {
            let level = rest.chars().take_while(|c| *c == '#').count() + 1;
            let text = rest.trim_start_matches('#').trim();
            blocks.push(Blk::Heading(level.min(6) as u8, runs_inline(text)));
            i += 1;
            continue;
        }
        if let Some(rest) = t.strip_prefix("- ") {
            let mut items = vec![runs_inline(rest)];
            i += 1;
            while i < n && lines[i].trim_start().starts_with("- ") { items.push(runs_inline(lines[i].trim_start()[2..].trim())); i += 1; }
            blocks.push(Blk::List { ordered: false, items });
            continue;
        }
        if let Some(rest) = t.strip_prefix("* ") {
            let mut items = vec![runs_inline(rest)];
            i += 1;
            while i < n && lines[i].trim_start().starts_with("* ") { items.push(runs_inline(lines[i].trim_start()[2..].trim())); i += 1; }
            blocks.push(Blk::List { ordered: false, items });
            continue;
        }
        if t.starts_with("- [") {
            let mut items = Vec::new();
            while i < n {
                let lt = lines[i].trim_start();
                if !lt.starts_with("- [") { break; }
                let text = lt.split_once("] ").map(|(_, r)| r).unwrap_or("").to_string();
                items.push(runs_inline(&text));
                i += 1;
            }
            blocks.push(Blk::List { ordered: false, items });
            continue;
        }
        if let Some(dot) = t.find(". ") {
            if t[..dot].chars().all(|c| c.is_ascii_digit()) {
                let mut items = vec![runs_inline(&t[dot + 2..])];
                i += 1;
                while i < n {
                    let l = lines[i].trim_start();
                    if let Some(d) = l.find(". ") {
                        if l[..d].chars().all(|c| c.is_ascii_digit()) { items.push(runs_inline(&l[d + 2..])); i += 1; continue; }
                    }
                    break;
                }
                blocks.push(Blk::List { ordered: true, items });
                continue;
            }
        }
        if t.starts_with("> ") || t == ">" {
            let mut inner = String::new();
            while i < n {
                let l = lines[i];
                if let Some(rest) = l.strip_prefix("> ") { inner.push_str(rest); inner.push('\n'); }
                else if l == ">" { inner.push('\n'); }
                else { break; }
                i += 1;
            }
            blocks.push(Blk::Quote(parse_markdown(&inner)));
            continue;
        }
        if t.starts_with('|') && i + 1 < n && is_table_sep(lines[i + 1]) {
            let mut rows: Vec<Vec<String>> = Vec::new();
            let mut j = i;
            while j < n && lines[j].trim_start().starts_with('|') { rows.push(table_cells(lines[j])); j += 1; }
            let header = rows.len() >= 2;
            let mut out_rows: Vec<Vec<String>> = Vec::new();
            if header { out_rows.push(rows[0].clone()); }
            out_rows.extend(rows.into_iter().skip(2));
            blocks.push(Blk::Table { header, rows: out_rows });
            i = j;
            continue;
        }
        let mut para = String::new();
        while i < n && !lines[i].trim().is_empty() {
            if !para.is_empty() { para.push('\n'); }
            para.push_str(lines[i].trim_end());
            i += 1;
        }
        blocks.push(Blk::Para(runs_inline(&para)));
    }
    blocks
}

fn is_table_sep(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|') && t.ends_with('|')
        && t[1..t.len() - 1].split('|').all(|c| c.trim().chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
}

fn table_cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().replace("\\|", "|")).collect()
}

// ---------------------------------------------------------------------------
// OOXML
// ---------------------------------------------------------------------------

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Farbwert `#rrggbb` → `rrggbb` (ohne Raute).
fn hex(c: &str) -> String { c.trim_start_matches('#').to_string() }

fn run_xml(r: &Run, schrift: &str) -> String {
    let font = if r.code { "Courier New" } else { schrift };
    let mut rpr = format!("<w:rFonts w:ascii=\"{}\" w:hAnsi=\"{}\"/>", esc(font), esc(font));
    if r.bold { rpr.push_str("<w:b/>"); }
    if r.italic { rpr.push_str("<w:i/>"); }
    if r.strike { rpr.push_str("<w:strike/>"); }
    if r.underline || r.link { rpr.push_str("<w:u w:val=\"single\"/>"); }
    if r.link { rpr.push_str("<w:color w:val=\"0563C1\"/>"); }
    format!("<w:r><w:rPr>{}</w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>", rpr, esc(&r.text))
}

fn para_xml(runs: &[Run], schrift: &str) -> String {
    let mut s = String::from("<w:p>");
    for r in runs { s.push_str(&run_xml(r, schrift)); }
    s.push_str("</w:p>");
    s
}

fn heading_xml(level: u8, runs: &[Run], stil: &Stil) -> String {
    let (size, before) = match level {
        1 => (36, 240), 2 => (30, 200), 3 => (26, 160), 4 => (24, 120), 5 => (22, 100), _ => (22, 80),
    };
    let font = if stil.ueberschrift.is_empty() { &stil.schrift } else { &stil.ueberschrift };
    let color = stil.akzent.as_deref().map(hex).unwrap_or_default();
    let mut s = format!("<w:p><w:pPr><w:spacing w:before=\"{before}\" w:after=\"120\"/><w:keepNext/></w:pPr>");
    for r in runs {
        let mut rpr = format!("<w:rFonts w:ascii=\"{}\" w:hAnsi=\"{}\"/><w:b/>", esc(font), esc(font));
        if !color.is_empty() { rpr.push_str(&format!("<w:color w:val=\"{}\"/>", color)); }
        rpr.push_str(&format!("<w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/>"));
        s.push_str(&format!("<w:r><w:rPr>{}</w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>", rpr, esc(&r.text)));
    }
    s.push_str("</w:p>");
    s
}

fn list_xml(ordered: bool, items: &[Vec<Run>], schrift: &str) -> String {
    let mut s = String::new();
    for (k, item) in items.iter().enumerate() {
        let marker = if ordered { format!("{}. ", k + 1) } else { "• ".to_string() };
        s.push_str("<w:p><w:pPr><w:ind w:left=\"567\" w:hanging=\"283\"/></w:pPr>");
        s.push_str(&format!("<w:r><w:rPr><w:rFonts w:ascii=\"{}\" w:hAnsi=\"{}\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>", esc(schrift), esc(schrift), esc(&marker)));
        for r in item { s.push_str(&run_xml(r, schrift)); }
        s.push_str("</w:p>");
    }
    s
}

fn code_xml(code: &str) -> String {
    let mut s = String::from("<w:p><w:pPr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"E6E6E6\"/><w:spacing w:after=\"0\"/></w:pPr>");
    for line in code.split('\n') {
        s.push_str(&format!("<w:r><w:rPr><w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>", esc(line)));
        s.push_str("<w:br/>");
    }
    s.push_str("</w:p>");
    s
}

fn table_xml(header: bool, rows: &[Vec<String>], stil: &Stil) -> String {
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    if cols == 0 { return String::new(); }
    let mut s = String::from("<w:tbl>");
    s.push_str("<w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblBorders>\
        <w:top w:val=\"single\" w:sz=\"4\" w:color=\"CCCCCC\"/><w:left w:val=\"single\" w:sz=\"4\" w:color=\"CCCCCC\"/>\
        <w:bottom w:val=\"single\" w:sz=\"4\" w:color=\"CCCCCC\"/><w:right w:val=\"single\" w:sz=\"4\" w:color=\"CCCCCC\"/>\
        <w:insideH w:val=\"single\" w:sz=\"4\" w:color=\"CCCCCC\"/><w:insideV w:val=\"single\" w:sz=\"4\" w:color=\"CCCCCC\"/>\
        </w:tblBorders></w:tblPr>");
    s.push_str("<w:tblGrid>");
    for _ in 0..cols { s.push_str("<w:gridCol w:w=\"2400\"/>"); }
    s.push_str("</w:tblGrid>");
    let accent = stil.akzent.as_deref().map(hex).unwrap_or_else(|| "333333".to_string());
    for (i, row) in rows.iter().enumerate() {
        let is_head = header && i == 0;
        s.push_str("<w:tr>");
        let mut cells = row.clone();
        cells.resize(cols, String::new());
        for cell in cells {
            s.push_str("<w:tc><w:tcPr>");
            if is_head { s.push_str(&format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{accent}\"/>")); }
            s.push_str("</w:tcPr>");
            let bold = if is_head { "<w:b/>" } else { "" };
            let color = if is_head { "FFFFFF" } else { "000000" };
            s.push_str(&format!("<w:p><w:r><w:rPr>{}<w:color w:val=\"{}\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", bold, color, esc(&cell)));
            s.push_str("</w:tc>");
        }
        s.push_str("</w:tr>");
    }
    s.push_str("</w:tbl>");
    s
}

fn logo_xml(rid: &str, width_px: u32, height_px: u32) -> String {
    let w_emu = (4.2_f64 * 360000.0) as u32;
    let h_emu = if height_px > 0 { (w_emu as f64 * height_px as f64 / width_px.max(1) as f64) as u32 } else { w_emu };
    format!(
        "<w:p><w:r><w:drawing>\
        <wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\">\
        <wp:extent cx=\"{w_emu}\" cy=\"{h_emu}\"/>\
        <wp:docPr id=\"1\" name=\"Logo 1\"/>\
        <a:graphic xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\">\
        <a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
        <pic:pic xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
        <pic:nvPicPr><pic:cNvPr id=\"1\" name=\"logo.png\"/><pic:cNvPicPr/></pic:nvPicPr>\
        <pic:blipFill><a:blip r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
        <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{w_emu}\" cy=\"{h_emu}\"/></a:xfrm>\
        <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr>\
        </pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"
    )
}

fn rule_xml(akzent: &str) -> String {
    let h = hex(akzent);
    format!("<w:p><w:pPr><w:pBdr><w:bottom w:val=\"single\" w:sz=\"19\" w:space=\"1\" w:color=\"{h}\"/></w:pBdr><w:spacing w:after=\"240\"/></w:pPr></w:p>")
}

// ---------------------------------------------------------------------------
// ZIP (STORE) mit CRC32
// ---------------------------------------------------------------------------

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn zip_store(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let mut offset: u32 = 0;
    for (name, data) in entries {
        let crc = crc32(data);
        let name_b = name.as_bytes();
        let lh = 30 + name_b.len() as u32;
        out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // STORE
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name_b.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_b);
        out.extend_from_slice(data);

        central.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name_b.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_b);

        offset += lh + data.len() as u32;
    }
    let cd_size = central.len() as u32;
    let cd_offset = offset;
    out.extend_from_slice(&central);
    out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

// ---------------------------------------------------------------------------
// Dokumentaufbau
// ---------------------------------------------------------------------------

fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" { return None; }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    Some((w, h))
}

/// Markdown → .docx-Bytes.
pub fn aus_markdown(md: &str, stil: &Stil) -> Vec<u8> {
    let blocks = parse_markdown(md);
    let mut body = String::new();
    let has_logo = stil.logo.is_some() && stil.masthead;
    let logo_size = stil.logo.as_deref().and_then(png_size);
    if has_logo {
        body.push_str(&logo_xml("rId2", logo_size.map(|(w, _)| w).unwrap_or(540), logo_size.map(|(_, h)| h).unwrap_or(220)));
        if let Some(a) = &stil.akzent { body.push_str(&rule_xml(a)); }
    }
    for b in &blocks {
        match b {
            Blk::Para(r) => body.push_str(&para_xml(r, &stil.schrift)),
            Blk::Heading(l, r) => body.push_str(&heading_xml(*l, r, stil)),
            Blk::List { ordered, items } => body.push_str(&list_xml(*ordered, items, &stil.schrift)),
            Blk::Code(c) => body.push_str(&code_xml(c)),
            Blk::Table { header, rows } => body.push_str(&table_xml(*header, rows, stil)),
            Blk::Rule => {
                let a = stil.akzent.as_deref().map(hex).unwrap_or_else(|| "CCCCCC".to_string());
                body.push_str(&format!("<w:p><w:pPr><w:pBdr><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"1\" w:color=\"{a}\"/></w:pBdr></w:pPr></w:p>"));
            }
            Blk::Quote(inner) => {
                for ib in inner {
                    if let Blk::Para(r) = ib {
                        let mut s = String::from("<w:p><w:pPr><w:ind w:left=\"567\"/><w:pBdr><w:left w:val=\"single\" w:sz=\"12\" w:space=\"4\" w:color=\"CCCCCC\"/></w:pBdr></w:pPr>");
                        for r in r { s.push_str(&run_xml(r, &stil.schrift)); }
                        s.push_str("</w:p>");
                        body.push_str(&s);
                    }
                }
            }
            Blk::PageBreak => body.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>"),
        }
    }
    let sect = "<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/>\
        <w:pgMar w:top=\"1134\" w:right=\"1134\" w:bottom=\"1134\" w:left=\"1134\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr>";
    let document = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"\
        xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
        <w:body>{body}{sect}</w:body></w:document>"
    );

    let styles = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
        <w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"{}\" w:hAnsi=\"{}\"/><w:sz w:val=\"22\"/><w:szCs w:val=\"22\"/></w:rPr></w:rPrDefault>\
        <w:pPrDefault><w:pPr><w:spacing w:after=\"120\" w:line=\"276\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults></w:styles>",
        esc(&stil.schrift), esc(&stil.schrift)
    );

    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Default Extension=\"png\" ContentType=\"image/png\"/>\
        <Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
        <Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/>\
        <Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/>\
        </Types>".to_string();

    let root_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/>\
        <Relationship Id=\"rId3\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/>\
        </Relationships>".to_string();

    let doc_rels = if has_logo {
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"media/logo.png\"/>\
        </Relationships>".to_string()
    } else {
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"/>".to_string()
    };

    let mut entries: Vec<(&str, Vec<u8>)> = vec![
        ("[Content_Types].xml", content_types.into_bytes()),
        ("_rels/.rels", root_rels.into_bytes()),
        ("word/document.xml", document.into_bytes()),
        ("word/styles.xml", styles.into_bytes()),
        ("word/_rels/document.xml.rels", doc_rels.into_bytes()),
        ("docProps/core.xml", format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title></cp:coreProperties>", esc(&stil.titel)).into_bytes()),
    ];
    if has_logo {
        entries.push(("word/media/logo.png", stil.logo.clone().unwrap()));
    }
    zip_store(&entries)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_bekannter_wert() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn ueberschrift_und_liste() {
        let stil = Stil { akzent: Some("#1d5c8a".into()), ..Default::default() };
        let md = "# Titel\n\n- eins\n- zwei\n";
        let b = aus_markdown(md, &stil);
        assert_eq!(&b[0..4], b"PK\x03\x04");
        let s = String::from_utf8_lossy(&b);
        assert!(s.contains("Titel"));
        assert!(s.contains("1d5c8a"));
    }

    #[test]
    fn umlaute_bleiben_erhalten() {
        let stil = Stil::default();
        let md = "Für die Bewerber:innen";
        let b = aus_markdown(md, &stil);
        let s = String::from_utf8_lossy(&b);
        assert!(s.contains("Bewerber"));
    }
}
