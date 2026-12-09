#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Paragraph,
    Heading(usize),
    Code(String),
    Image(String),
    Spacer,
}
#[derive(Clone, Debug)]
pub struct Block {
    pub kind: Kind,
    pub text: String,
    pub original: String,
    pub dirty: bool,
}
impl Block {
    pub fn new(kind: Kind, text: String) -> Self {
        Self {
            kind,
            text,
            original: String::new(),
            dirty: true,
        }
    }
    pub fn encode(&self) -> String {
        if !self.dirty {
            return self.original.clone();
        }
        let end = if self.original.is_empty() {
            "\n\n"
        } else if self.original.ends_with('\n') {
            "\n"
        } else {
            ""
        };
        match &self.kind {
            Kind::Paragraph => format!("{}{end}", self.text),
            Kind::Heading(level) => format!("{} {}{end}", "#".repeat(*level), self.text),
            Kind::Code(lang) => format!("{}{end}", crate::format::fenced(&self.text, lang)),
            Kind::Image(path) => format!("![Screenshot]({path}){end}"),
            Kind::Spacer => self.original.clone(),
        }
    }
}
#[derive(Default)]
pub struct Page {
    pub blocks: Vec<Block>,
}
impl Page {
    pub fn parse(source: &str) -> Self {
        let mut lines = vec![];
        let mut offset = 0;
        for line in source.split_inclusive('\n') {
            lines.push((offset, offset + line.len(), line));
            offset += line.len();
        }
        let mut i = 0;
        let mut blocks = vec![];
        while i < lines.len() {
            let start = i;
            let trimmed = lines[i].2.trim();
            let kind;
            let text;
            if trimmed.is_empty() {
                while i + 1 < lines.len() && lines[i + 1].2.trim().is_empty() {
                    i += 1;
                }
                kind = Kind::Spacer;
                text = String::new();
            } else if trimmed.starts_with("```") {
                let fence_len = trimmed.chars().take_while(|c| *c == '`').count();
                let language = trimmed[fence_len..].trim().to_owned();
                let body_start = lines[i].1;
                i += 1;
                while i < lines.len() && !lines[i].2.trim().starts_with(&"`".repeat(fence_len)) {
                    i += 1;
                }
                let body_end = if i < lines.len() {
                    lines[i].0
                } else {
                    source.len()
                };
                text = source[body_start..body_end]
                    .strip_suffix('\n')
                    .unwrap_or(&source[body_start..body_end])
                    .to_owned();
                kind = Kind::Code(language);
                if i >= lines.len() {
                    i = lines.len() - 1;
                }
            } else if trimmed.starts_with("![") && trimmed.ends_with(')') && trimmed.contains("](")
            {
                let path = trimmed
                    .split_once("](")
                    .map(|(_, p)| p.trim_end_matches(')').to_owned())
                    .unwrap_or_default();
                kind = Kind::Image(path.clone());
                text = path;
            } else if trimmed.starts_with('#')
                && trimmed.chars().take_while(|c| *c == '#').count() <= 6
                && trimmed
                    .chars()
                    .nth(trimmed.chars().take_while(|c| *c == '#').count())
                    == Some(' ')
            {
                let level = trimmed.chars().take_while(|c| *c == '#').count();
                kind = Kind::Heading(level);
                text = trimmed[level + 1..].to_owned();
            } else {
                while i + 1 < lines.len() {
                    let next = lines[i + 1].2.trim();
                    if next.is_empty()
                        || next.starts_with("```")
                        || next.starts_with("![")
                        || next.starts_with('#')
                    {
                        break;
                    }
                    i += 1;
                }
                kind = Kind::Paragraph;
                text = source[lines[start].0..lines[i].1]
                    .trim_end_matches('\n')
                    .to_owned();
            }
            blocks.push(Block {
                kind,
                text,
                original: source[lines[start].0..lines[i].1].to_owned(),
                dirty: false,
            });
            i += 1;
        }
        if blocks.is_empty() {
            blocks.push(Block {
                kind: Kind::Paragraph,
                text: String::new(),
                original: String::new(),
                dirty: false,
            });
        }
        Self { blocks }
    }
    pub fn encode(&self) -> String {
        self.blocks.iter().map(Block::encode).collect()
    }
}
