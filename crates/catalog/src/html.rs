//! Pulls public metadata out of a page head. Never reads course content.

use pathway_core::classify::RawRecord;

/// Value of `attr` inside one tag's text.
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(name) {
        let at = from + i;
        let bounded = lower[..at].ends_with(|c: char| c.is_ascii_whitespace());
        let rest = tag[at + name.len()..].trim_start();
        if bounded && let Some(v) = rest.strip_prefix('=') {
            let v = v.trim_start();
            return match v.chars().next()? {
                q @ ('"' | '\'') => v[1..].split(q).next(),
                _ => v.split(|c: char| c.is_ascii_whitespace() || c == '>').next(),
            };
        }
        from = at + name.len();
    }
    None
}

/// End of a tag: the first `>` outside a quoted value.
fn tag_end(s: &str) -> usize {
    let mut quote = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (None, '>') => return i,
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), c) if q == c => quote = None,
            _ => {}
        }
    }
    s.len()
}

fn meta<'a>(html: &'a str, key: &str) -> Option<&'a str> {
    html.split("<meta").skip(1).find_map(|t| {
        let tag = &t[..tag_end(t)];
        let name = attr(tag, "property").or_else(|| attr(tag, "name"))?;
        name.eq_ignore_ascii_case(key).then(|| attr(tag, "content"))?
    })
}

/// Decode entities, drop markup and control characters, collapse spaces.
pub fn clean(s: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                text.push(' ');
            }
            _ if in_tag => {}
            c if c.is_control() => text.push(' '),
            c => text.push(c),
        }
    }
    let text = text
        .replace("&nbsp;", " ")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&quot;", "\"")
        // Decoded brackets are removed: records hold plain text only.
        .replace("&lt;", "")
        .replace("&gt;", "")
        .replace("&amp;", "&");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn title(html: &str) -> String {
    let own = || {
        let start = html.find("<title")?;
        let body = &html[start..];
        let body = &body[body.find('>')? + 1..];
        Some(&body[..body.find("</title")?])
    };
    clean(meta(html, "og:title").or_else(own).unwrap_or(""))
}

pub fn record(url: &str, html: &str) -> RawRecord {
    let description = meta(html, "og:description").or_else(|| meta(html, "description"));
    RawRecord {
        title: title(html),
        url: url.into(),
        // Enough to classify; not a copy of the page.
        description: clean(description.unwrap_or("")).chars().take(300).collect(),
        ..RawRecord::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_head_metadata_as_plain_text() {
        let html = r#"<html><head><title>Fallback</title>
            <meta content="A &amp; B <b>x</b>" property="og:title">
            <meta name='description' content='One  two&lt;script&gt;'></head>"#;
        let r = record("https://aws.amazon.com/x", html);
        assert_eq!(r.title, "A & B x");
        assert_eq!(r.description, "One twoscript");
        assert_eq!(title("<title data-x=1> T </title>"), "T");
        assert_eq!(title("no head"), "");
    }
}
