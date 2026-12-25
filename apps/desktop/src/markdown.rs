use crate::theme::Palette;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, CornerRadius, FontId, Frame, Margin, RichText, Stroke};

pub enum MdBlock {
    Heading(usize, String),
    Paragraph(String),
    Bullet(String),
    Code { lang: String, code: String },
}

pub fn parse_markdown(input: &str) -> Vec<MdBlock> {
    let mut blocks = Vec::new();
    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_lines: Vec<String> = Vec::new();
    let mut para_lines: Vec<String> = Vec::new();

    let flush_para = |para: &mut Vec<String>, out: &mut Vec<MdBlock>| {
        if !para.is_empty() {
            out.push(MdBlock::Paragraph(para.join("\n")));
            para.clear();
        }
    };

    for line in input.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("```") {
            if in_code {
                blocks.push(MdBlock::Code {
                    lang: std::mem::take(&mut code_lang),
                    code: code_lines.join("\n"),
                });
                code_lines.clear();
                in_code = false;
            } else {
                flush_para(&mut para_lines, &mut blocks);
                code_lang = rest.trim().to_string();
                in_code = true;
            }
            continue;
        }
        if in_code {
            code_lines.push(line.to_string());
            continue;
        }
        if trimmed.is_empty() {
            flush_para(&mut para_lines, &mut blocks);
        } else if let Some(h) = trimmed.strip_prefix("### ") {
            flush_para(&mut para_lines, &mut blocks);
            blocks.push(MdBlock::Heading(3, h.to_string()));
        } else if let Some(h) = trimmed.strip_prefix("## ") {
            flush_para(&mut para_lines, &mut blocks);
            blocks.push(MdBlock::Heading(2, h.to_string()));
        } else if let Some(h) = trimmed.strip_prefix("# ") {
            flush_para(&mut para_lines, &mut blocks);
            blocks.push(MdBlock::Heading(1, h.to_string()));
        } else if let Some(b) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            flush_para(&mut para_lines, &mut blocks);
            blocks.push(MdBlock::Bullet(b.to_string()));
        } else {
            para_lines.push(line.to_string());
        }
    }
    if in_code && !code_lines.is_empty() {
        blocks.push(MdBlock::Code {
            lang: code_lang,
            code: code_lines.join("\n"),
        });
    }
    flush_para(&mut para_lines, &mut blocks);
    blocks
}

pub fn render_markdown(ui: &mut egui::Ui, text: &str, p: Palette, id_salt: usize) {
    let blocks = parse_markdown(text);
    for (bi, block) in blocks.into_iter().enumerate() {
        match block {
            MdBlock::Heading(level, h) => {
                let size = match level {
                    1 => 17.5,
                    2 => 15.0,
                    _ => 13.5,
                };
                ui.add_space(4.0);
                ui.label(RichText::new(h).strong().size(size).color(p.text));
            }
            MdBlock::Bullet(b) => {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("•").color(p.brand_soft));
                    ui.label(render_inline_job(&b, 13.0, p));
                });
            }
            MdBlock::Paragraph(txt) => {
                ui.label(render_inline_job(&txt, 13.0, p));
            }
            MdBlock::Code { lang, code } => {
                ui.add_space(3.0);
                Frame::new()
                    .fill(p.bg_input)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(CornerRadius::same(7))
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let label = if lang.is_empty() { "code" } else { lang.as_str() };
                            ui.label(
                                RichText::new(label)
                                    .monospace()
                                    .size(10.0)
                                    .color(p.text_muted),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let btn_id = ui.id().with(("copy", id_salt, bi));
                                    if ui
                                        .small_button(
                                            RichText::new("Copy")
                                                .size(10.0)
                                                .color(p.brand_soft),
                                        )
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(code.clone());
                                        let _ = btn_id;
                                    }
                                },
                            );
                        });
                        ui.separator();
                        egui::ScrollArea::horizontal()
                            .id_salt(("code_scroll", id_salt, bi))
                            .show(ui, |ui| {
                                let mut job = LayoutJob::default();
                                for (li, line) in code.lines().enumerate() {
                                    append_highlighted_line(&mut job, line, p, 11.8);
                                    if li + 1 < code.lines().count() {
                                        job.append(
                                            "\n",
                                            0.0,
                                            TextFormat::simple(
                                                FontId::monospace(11.8),
                                                p.text,
                                            ),
                                        );
                                    }
                                }
                                ui.label(job);
                            });
                    });
                ui.add_space(3.0);
            }
        }
    }
}

fn render_inline_job(text: &str, size: f32, p: Palette) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut chars = text.chars().peekable();
    let mut buf = String::new();

    let flush = |buf: &mut String, job: &mut LayoutJob| {
        if !buf.is_empty() {
            job.append(
                buf,
                0.0,
                TextFormat::simple(FontId::proportional(size), p.text),
            );
            buf.clear();
        }
    };

    while let Some(c) = chars.next() {
        if c == '`' {
            flush(&mut buf, &mut job);
            let mut code = String::new();
            for nc in chars.by_ref() {
                if nc == '`' {
                    break;
                }
                code.push(nc);
            }
            let mut tf = TextFormat::simple(FontId::monospace(size - 1.0), p.brand_soft);
            tf.background = p.bg_elevated;
            job.append(&format!(" {code} "), 0.0, tf);
        } else if c == '*' && chars.peek() == Some(&'*') {
            chars.next();
            flush(&mut buf, &mut job);
            let mut bold = String::new();
            while let Some(nc) = chars.next() {
                if nc == '*' && chars.peek() == Some(&'*') {
                    chars.next();
                    break;
                }
                bold.push(nc);
            }
            job.append(
                &bold,
                0.0,
                TextFormat::simple(FontId::proportional(size), p.text),
            );
        } else {
            buf.push(c);
        }
    }
    flush(&mut buf, &mut job);
    job
}

pub fn highlight_line_job(line: &str, p: Palette, size: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    append_highlighted_line(&mut job, line, p, size);
    job
}

fn append_highlighted_line(job: &mut LayoutJob, line: &str, p: Palette, size: f32) {
    let font = FontId::monospace(size);
    let trimmed = line.trim_start();
    if trimmed.starts_with("//") || trimmed.starts_with('#') {
        job.append(
            line,
            0.0,
            TextFormat::simple(font, p.text_muted),
        );
        return;
    }

    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch == '"' || ch == '\'' || ch == '`' {
            let start = i;
            let q = ch;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                } else if bytes[i] as char == q {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            job.append(
                &line[start..i],
                0.0,
                TextFormat::simple(font.clone(), p.success),
            );
        } else if ch == '/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            job.append(
                &line[i..],
                0.0,
                TextFormat::simple(font.clone(), p.text_muted),
            );
            break;
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let col = if is_keyword(word) {
                p.brand_soft
            } else if word.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                p.info
            } else {
                p.text
            };
            job.append(word, 0.0, TextFormat::simple(font.clone(), col));
        } else if ch.is_ascii_digit() {
            let start = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            job.append(
                &line[start..i],
                0.0,
                TextFormat::simple(font.clone(), p.warning),
            );
        } else {
            let next = line[i..]
                .chars()
                .next()
                .map(|c| c.len_utf8())
                .unwrap_or(1);
            job.append(
                &line[i..i + next],
                0.0,
                TextFormat::simple(font.clone(), p.text_sec),
            );
            i += next;
        }
    }
}

fn is_keyword(w: &str) -> bool {
    matches!(
        w,
        "fn" | "let"
            | "mut"
            | "pub"
            | "struct"
            | "enum"
            | "impl"
            | "use"
            | "mod"
            | "match"
            | "if"
            | "else"
            | "for"
            | "while"
            | "loop"
            | "return"
            | "async"
            | "await"
            | "const"
            | "function"
            | "export"
            | "import"
            | "from"
            | "class"
            | "interface"
            | "type"
            | "new"
            | "true"
            | "false"
            | "null"
            | "def"
            | "self"
            | "crate"
            | "where"
    )
}
