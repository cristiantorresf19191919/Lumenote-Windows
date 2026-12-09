use eframe::egui::{self, Color32, FontId, TextFormat, text::LayoutJob};
#[derive(Clone, Copy)]
enum Token {
    Plain,
    Keyword,
    Type,
    String,
    Number,
    Comment,
    Function,
    Key,
    Punctuation,
}
fn color(token: Token, dark: bool) -> Color32 {
    let hex = match (token, dark) {
        (Token::Keyword, true) => 0xC792EA,
        (Token::Keyword, false) => 0x8B4FBF,
        (Token::Type, true) => 0x7FDBCA,
        (Token::Type, false) => 0x1F7A6B,
        (Token::String, true) => 0xC3E88D,
        (Token::String, false) => 0x3F7A24,
        (Token::Number, true) => 0xF78C6C,
        (Token::Number, false) => 0xA64A17,
        (Token::Comment, true) => 0x7C89A0,
        (Token::Comment, false) => 0x626D80,
        (Token::Function, true) => 0x82AAFF,
        (Token::Function, false) => 0x2E5FBF,
        (Token::Key, true) => 0xFFCB6B,
        (Token::Key, false) => 0x886015,
        (Token::Punctuation, true) => 0x9AA5BD,
        (Token::Punctuation, false) => 0x5A6478,
        (_, true) => 0xEEEDE8,
        (_, false) => 0x20252B,
    };
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
fn append(job: &mut LayoutJob, text: &str, token: Token, dark: bool, size: f32) {
    job.append(
        text,
        0.,
        TextFormat {
            font_id: FontId::monospace(size),
            color: color(token, dark),
            ..Default::default()
        },
    );
}
pub fn highlight(text: &str, language: &str, dark: bool, size: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    if language == "url" {
        let mut start = 0;
        let mut token = Token::Keyword;
        for (i, c) in text.char_indices() {
            if [':', '/', '?', '&', '=', '%', '#'].contains(&c) {
                append(&mut job, &text[start..i], token, dark, size);
                append(
                    &mut job,
                    &text[i..i + c.len_utf8()],
                    Token::Punctuation,
                    dark,
                    size,
                );
                token = match c {
                    '=' => Token::Number,
                    '?' | '&' => Token::Key,
                    ':' => Token::Type,
                    '/' => Token::String,
                    '#' => Token::Comment,
                    _ => token,
                };
                start = i + c.len_utf8();
            }
        }
        append(&mut job, &text[start..], token, dark, size);
        return job;
    }
    let mut i = 0;
    while i < text.len() {
        let c = text[i..].chars().next().unwrap_or(' ');
        let start = i;
        let token;
        if text[i..].starts_with("//") || (c == '#' && ["bash", "sh", "python"].contains(&language))
        {
            i += text[i..].find('\n').unwrap_or(text.len() - i);
            token = Token::Comment;
        } else if text[i..].starts_with("/*") {
            i += text[i + 2..]
                .find("*/")
                .map(|n| n + 4)
                .unwrap_or(text.len() - i);
            token = Token::Comment;
        } else if ['\'', '"', '`'].contains(&c) {
            i += c.len_utf8();
            let mut escape = false;
            while i < text.len() {
                let next = text[i..].chars().next().unwrap_or(' ');
                i += next.len_utf8();
                if escape {
                    escape = false;
                } else if next == '\\' {
                    escape = true;
                } else if next == c {
                    break;
                }
            }
            let quoted = &text[start..i];
            let rest = text[i..].trim_start();
            if c == '"' && rest.starts_with(':') {
                token = Token::Key;
            } else {
                token = Token::String;
            }
            if ["bash", "curl", "sh"].contains(&language)
                && ["-H", "--header"]
                    .iter()
                    .any(|flag| text[..start].trim_end().ends_with(flag))
                && let Some(colon) = quoted.find(':')
            {
                append(&mut job, &quoted[..colon], Token::Type, dark, size);
                append(&mut job, &quoted[colon..], Token::String, dark, size);
                continue;
            }
        } else if c.is_ascii_digit() {
            i += c.len_utf8();
            while i < text.len()
                && text.as_bytes()[i].is_ascii()
                && (text.as_bytes()[i].is_ascii_alphanumeric()
                    || b"._".contains(&text.as_bytes()[i]))
            {
                i += 1;
            }
            token = Token::Number;
        } else if c.is_alphabetic() || c == '_' || c == '$' {
            i += c.len_utf8();
            while i < text.len() {
                let next = text[i..].chars().next().unwrap_or(' ');
                if next.is_alphanumeric() || next == '_' || next == '$' {
                    i += next.len_utf8();
                } else {
                    break;
                }
            }
            let word = &text[start..i];
            let keyword="const let var function return if else for while class interface type enum public private protected static final void new this super import export from async await extends implements package fun val data sealed object suspend override when in is as null true false def func struct match impl fn use pub readonly keyof satisfies throw throws try catch finally".split_whitespace().any(|k|k==word);
            token = if keyword {
                Token::Keyword
            } else if word.chars().next().is_some_and(char::is_uppercase)
                || [
                    "string", "number", "boolean", "int", "double", "float", "long",
                ]
                .contains(&word)
            {
                Token::Type
            } else if text[i..].trim_start().starts_with('(') {
                Token::Function
            } else {
                Token::Plain
            };
        } else {
            i += c.len_utf8();
            token = if c.is_ascii_punctuation() {
                Token::Punctuation
            } else {
                Token::Plain
            };
        }
        append(&mut job, &text[start..i], token, dark, size);
    }
    job
}
#[derive(Default)]
struct Highlighter;
impl<'a> egui::cache::ComputerMut<(&'a str, &'a str, bool, u32), LayoutJob> for Highlighter {
    fn compute(&mut self, key: (&'a str, &'a str, bool, u32)) -> LayoutJob {
        highlight(key.0, key.1, key.2, f32::from_bits(key.3))
    }
}
pub fn cached(ctx: &egui::Context, text: &str, lang: &str, dark: bool, size: f32) -> LayoutJob {
    ctx.memory_mut(|m| {
        m.caches
            .cache::<egui::cache::FrameCache<LayoutJob, Highlighter>>()
            .get((text, lang, dark, size.to_bits()))
    })
}
