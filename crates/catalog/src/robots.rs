//! robots.txt rules (RFC 9309): longest match wins, `Allow` breaks ties.

#[derive(Debug, Default, Clone)]
pub struct Robots {
    rules: Vec<(bool, String)>,
    pub crawl_delay: Option<u64>,
}

impl Robots {
    /// Keep the rules for `agent`, or for `*` when it is not named.
    pub fn parse(text: &str, agent: &str) -> Robots {
        let agent = agent.to_ascii_lowercase();
        let (mut own, mut any) = (Robots::default(), Robots::default());
        let mut found_own = false;
        // Agents of the group being read, and whether its rules have begun.
        let (mut is_own, mut is_any, mut in_rules) = (false, false, false);
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let (key, value) = (key.trim().to_ascii_lowercase(), value.trim());
            if key == "user-agent" {
                if in_rules {
                    (is_own, is_any, in_rules) = (false, false, false);
                }
                let v = value.to_ascii_lowercase();
                is_any |= v == "*";
                if !v.is_empty() && v != "*" && agent.starts_with(&v) {
                    is_own = true;
                    found_own = true;
                }
                continue;
            }
            if !matches!(key.as_str(), "allow" | "disallow" | "crawl-delay") {
                continue;
            }
            in_rules = true;
            for (applies, set) in [(is_own, &mut own), (is_any, &mut any)] {
                if !applies {
                    continue;
                }
                match key.as_str() {
                    "crawl-delay" => set.crawl_delay = value.parse::<f64>().ok().map(|d| d.ceil() as u64),
                    _ if value.is_empty() => {}
                    k => set.rules.push((k == "allow", value.to_string())),
                }
            }
        }
        if found_own { own } else { any }
    }

    /// Refuse everything, for when robots.txt cannot be read.
    pub fn deny_all() -> Robots {
        Robots {
            rules: vec![(false, "/".into())],
            crawl_delay: None,
        }
    }

    pub fn allows(&self, path: &str) -> bool {
        self.rules
            .iter()
            .filter(|(_, pattern)| matches(pattern, path))
            .max_by_key(|(allow, pattern)| (pattern.len(), *allow))
            .is_none_or(|(allow, _)| *allow)
    }
}

fn matches(pattern: &str, path: &str) -> bool {
    let (pattern, anchored) = match pattern.strip_suffix('$') {
        Some(p) => (p, true),
        None => (pattern, false),
    };
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or("");
    let Some(mut rest) = path.strip_prefix(first) else {
        return false;
    };
    let parts: Vec<&str> = parts.collect();
    if parts.is_empty() {
        return !anchored || rest.is_empty();
    }
    for (i, part) in parts.iter().enumerate() {
        if anchored && i == parts.len() - 1 {
            return rest.ends_with(part);
        }
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_match_and_wildcards() {
        let r = Robots::parse(
            "User-agent: other\nDisallow: /\n\nUser-agent: *\nCrawl-delay: 3\nDisallow: /private\nAllow: /private/ok\nDisallow: /*.pdf$\n",
            "learning-catalog",
        );
        assert!(r.allows("/public"));
        assert!(!r.allows("/private/x"));
        assert!(r.allows("/private/ok/1"));
        assert!(!r.allows("/a/b.pdf"));
        assert!(r.allows("/a/b.pdfx"));
        assert_eq!(r.crawl_delay, Some(3));
    }

    #[test]
    fn named_group_replaces_the_default() {
        let r = Robots::parse(
            "User-agent: *\nDisallow: /\nUser-agent: Learning-Catalog\nDisallow: /x\n",
            "learning-catalog/1",
        );
        assert!(r.allows("/y") && !r.allows("/x"));
        assert!(Robots::parse("", "a").allows("/"));
        assert!(!Robots::deny_all().allows("/"));
    }
}
