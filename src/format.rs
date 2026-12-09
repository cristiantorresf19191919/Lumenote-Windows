/// Split shell words while retaining exact source spelling. Never execute commands.
pub fn curl(source: &str) -> Result<String, String> {
    let source = source.trim();
    let mut words = vec![];
    let mut start = None;
    let mut quote = None;
    let mut escape = false;
    for (i, c) in source.char_indices() {
        if escape {
            escape = false;
            continue;
        }
        if let Some(q) = quote {
            if c == q {
                quote = None;
            } else if c == '\\' && q == '"' {
                escape = true;
            }
            continue;
        }
        if c == '\'' || c == '"' {
            start.get_or_insert(i);
            quote = Some(c);
            continue;
        }
        if c == '\\' {
            if source[i + 1..].starts_with('\n') {
                if let Some(a) = start.take() {
                    words.push(source[a..i].trim().to_owned());
                }
                continue;
            }
            escape = true;
            start.get_or_insert(i);
            continue;
        }
        if "|;&`<>".contains(c) || source[i..].starts_with("$(") {
            return Err(
                "Only a single cURL command is formatted; shell operators stay unchanged".into(),
            );
        }
        if c.is_whitespace() {
            if let Some(a) = start.take() {
                let word = source[a..i].trim();
                if !word.is_empty() {
                    words.push(word.to_owned());
                }
            }
        } else {
            start.get_or_insert(i);
        }
    }
    if quote.is_some() || escape {
        return Err("Unclosed quote or escape; selection was kept unchanged".into());
    }
    if let Some(a) = start {
        words.push(source[a..].to_owned());
    }
    if words.first().map(String::as_str) != Some("curl") {
        return Err("Select a command starting with curl".into());
    }
    let mut out = String::from("curl");
    for word in words.into_iter().skip(1) {
        if word.starts_with('-') {
            out.push_str(" \\\n  ");
        } else {
            out.push(' ');
        }
        out.push_str(&word);
    }
    Ok(out)
}
pub fn language(source: &str) -> &'static str {
    let s = source.trim();
    if s.starts_with("curl ") {
        "bash"
    } else if s.starts_with("https://") || s.starts_with("http://") {
        "url"
    } else if serde_json::from_str::<serde_json::Value>(s).is_ok() {
        "json"
    } else if s.contains("fun ") || s.contains("val ") || s.contains("data class ") {
        "kotlin"
    } else if s.contains("public class ") || s.contains("System.out") || s.contains("import java.")
    {
        "java"
    } else if s.contains("interface ")
        || s.contains(": string")
        || s.contains(": number")
        || s.contains("type ")
    {
        "typescript"
    } else if s.contains("const ") || s.contains("function ") || s.contains("=>") {
        "javascript"
    } else if s.contains("def ") {
        "python"
    } else if s.contains("func ") {
        "swift"
    } else {
        "text"
    }
}
pub fn fenced(source: &str, lang: &str) -> String {
    let longest = source.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    format!("{fence}{lang}\n{}\n{fence}", source.trim_end())
}
pub fn char_range_to_bytes(text: &str, range: std::ops::Range<usize>) -> std::ops::Range<usize> {
    let index = |char_index| {
        text.char_indices()
            .nth(char_index)
            .map(|(i, _)| i)
            .unwrap_or(text.len())
    };
    index(range.start)..index(range.end)
}
