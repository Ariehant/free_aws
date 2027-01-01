//! Polite HTTP: permitted hosts only, robots.txt, slow rate, disk cache.

use crate::robots::Robots;
use pathway_core::validate::{is_official, safe_url};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};
use ureq::tls::{RootCerts, TlsConfig};

/// Generic on purpose: identifies the kind of client, not its operator.
const USER_AGENT: &str = "learning-catalog-linkcheck/0.1 (low-rate metadata check)";
const MAX_BODY: u64 = 3 * 1024 * 1024;

/// Hosts whose material is openly licensed. The AWS Site Terms rule out robots
/// and data mining on the rest of the AWS site, so other hosts need permission.
pub const OPEN_HOSTS: &[&str] = &["docs.aws.amazon.com"];

pub struct Web {
    permitted: Vec<String>,
    agent: ureq::Agent,
    cache: PathBuf,
    max_age: Duration,
    delay: Duration,
    robots: BTreeMap<String, Robots>,
    last: BTreeMap<String, Instant>,
}

pub struct Page {
    pub status: u16,
    /// Where the request ended up after redirects.
    pub final_url: String,
    pub body: String,
}

impl Web {
    pub fn new(cache: PathBuf, max_age_days: u64, delay_seconds: u64, permitted: Vec<String>) -> Web {
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(30)))
            .max_redirects(5)
            .user_agent(USER_AGENT)
            // The system trust store, so corporate and CI proxies work.
            .tls_config(TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build())
            .build()
            .into();
        Web {
            permitted,
            agent,
            cache,
            max_age: Duration::from_secs(max_age_days * 86_400),
            delay: Duration::from_secs(delay_seconds.max(1)),
            robots: BTreeMap::new(),
            last: BTreeMap::new(),
        }
    }

    /// Whether this tool may request the address at all.
    pub fn permits(&self, url: &str) -> bool {
        is_official(url)
            && safe_url(url).is_some_and(|(h, _)| OPEN_HOSTS.contains(&h) || self.permitted.iter().any(|p| p == h))
    }

    pub fn get(&mut self, url: &str) -> Result<Page, String> {
        if !self.permits(url) {
            return Err(
                "not requested: this host's terms do not allow automated requests (see docs/DATA_SOURCING.md)".into(),
            );
        }
        if let Some(page) = self.cached(url) {
            return Ok(page);
        }
        let (host, path) = safe_url(url).ok_or("unsafe address")?;
        let host = host.to_string();
        let path = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{path}")
        };
        let rules = self.rules(&host);
        if !rules.allows(&path) {
            return Err("robots.txt does not allow this page".into());
        }
        self.wait(&host, rules.crawl_delay);
        let page = self.request(url)?;
        if !self.permits(&page.final_url) {
            return Err(format!("redirects to another host: {}", page.final_url));
        }
        // Do not remember failures that may be temporary.
        if page.status < 429 {
            self.store(url, &page);
        }
        Ok(page)
    }

    fn request(&self, url: &str) -> Result<Page, String> {
        use ureq::ResponseExt;
        let mut res = self.agent.get(url).call().map_err(|e| e.to_string())?;
        let final_url = res.get_uri().to_string();
        let status = res.status().as_u16();
        let body = res
            .body_mut()
            .with_config()
            .limit(MAX_BODY)
            .lossy_utf8(true)
            .read_to_string()
            .unwrap_or_default();
        Ok(Page {
            status,
            final_url,
            body,
        })
    }

    fn rules(&mut self, host: &str) -> Robots {
        if let Some(r) = self.robots.get(host) {
            return r.clone();
        }
        self.wait(host, None);
        let rules = match self.request(&format!("https://{host}/robots.txt")) {
            Ok(p) if p.status == 200 => Robots::parse(&p.body, USER_AGENT),
            // RFC 9309: a missing file allows; an unreachable one forbids.
            Ok(p) if (400..500).contains(&p.status) => Robots::default(),
            _ => Robots::deny_all(),
        };
        self.robots.insert(host.into(), rules.clone());
        rules
    }

    fn wait(&mut self, host: &str, crawl_delay: Option<u64>) {
        let delay = self.delay.max(Duration::from_secs(crawl_delay.unwrap_or(0).min(60)));
        if let Some(last) = self.last.get(host) {
            sleep(delay.saturating_sub(last.elapsed()));
        }
        self.last.insert(host.into(), Instant::now());
    }

    fn key(&self, url: &str) -> PathBuf {
        // FNV-1a: a file name, not a security boundary.
        let hash = url.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        self.cache.join(format!("{hash:016x}.txt"))
    }

    fn cached(&self, url: &str) -> Option<Page> {
        let path = self.key(url);
        let age = SystemTime::now()
            .duration_since(fs::metadata(&path).ok()?.modified().ok()?)
            .ok()?;
        if age > self.max_age {
            return None;
        }
        let text = fs::read_to_string(path).ok()?;
        let mut parts = text.splitn(4, '\n');
        if parts.next()? != url {
            return None;
        }
        Some(Page {
            status: parts.next()?.parse().ok()?,
            final_url: parts.next()?.into(),
            body: parts.next()?.into(),
        })
    }

    fn store(&self, url: &str, p: &Page) {
        // A cache that cannot be written only costs a repeat request.
        let _ = fs::create_dir_all(&self.cache);
        let _ = fs::write(
            self.key(url),
            format!("{url}\n{}\n{}\n{}", p.status, p.final_url, p.body),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_permitted_hosts_are_requested() {
        let mut web = Web::new(
            PathBuf::from("unused"),
            1,
            1,
            vec!["aws.amazon.com".into(), "example.com".into()],
        );
        assert!(web.permits("https://docs.aws.amazon.com/x"));
        assert!(web.permits("https://aws.amazon.com/x"), "named by the caller");
        assert!(!web.permits("https://skillbuilder.aws/x"));
        assert!(!web.permits("https://example.com/x"), "never outside AWS");
        assert!(web.get("https://skillbuilder.aws/x").is_err());
    }
}
