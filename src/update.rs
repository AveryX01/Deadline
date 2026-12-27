//! Checks GitHub for a newer release. Only ever tells the user: nothing is
//! downloaded or installed.

use std::sync::mpsc::{self, Receiver};

use crate::curl;

/// GitHub redirects this to `.../releases/tag/<newest tag>`.
const LATEST: &str = "https://github.com/AveryX01/Deadline/releases/latest";
/// Every release, for the version number's link.
pub const RELEASES: &str = "https://github.com/AveryX01/Deadline/releases";

/// This version, as in its release tag: "v1.0", or "v1.0.1".
pub fn current() -> String {
    let version = env!("CARGO_PKG_VERSION");
    format!("v{}", version.strip_suffix(".0").unwrap_or(version))
}

/// Where to download a release from.
pub fn page(tag: &str) -> String {
    format!("{RELEASES}/tag/{tag}")
}

/// Checks in the background. Receives the newest release's tag if it's newer than this.
pub fn check(repaint: impl Fn() + Send + 'static) -> Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if let Some(tag) = latest_tag().filter(|tag| is_newer(tag, &current())) {
            let _ = tx.send(tag);
            repaint();
        }
    });
    rx
}

fn latest_tag() -> Option<String> {
    let headers = curl::get(&["--head", "--max-time", "10"], LATEST)?;
    tag_from_headers(&String::from_utf8_lossy(&headers))
}

fn tag_from_headers(headers: &str) -> Option<String> {
    headers.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        let (_, tag) = value.trim().split_once("/releases/tag/")?;
        name.eq_ignore_ascii_case("location").then(|| tag.to_owned())
    })
}

/// `v1.2`, `1.2` and `1.2.0` are all the same version. `None` for anything else.
fn parse(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.trim_start_matches(['v', 'V']).split('.');
    let mut numbers = [parts.next()?.parse().ok()?, 0, 0];
    for slot in &mut numbers[1..] {
        if let Some(part) = parts.next() {
            *slot = part.parse().ok()?;
        }
    }
    parts.next().is_none().then_some(numbers)
}

fn is_newer(tag: &str, than: &str) -> bool {
    matches!((parse(tag), parse(than)), (Some(new), Some(old)) if new > old)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(is_newer("v1.1", "v1.0"));
        assert!(is_newer("1.10.0", "1.9.9"));
        assert!(is_newer("v1.0.1", "v1.0"));
        assert!(!is_newer("v1.0.0", "v1.0"));
        assert!(!is_newer("v0.9.9", "v1.0"));
        assert!(!is_newer("main", "v1.0"));
        assert!(parse(&current()).is_some());
    }

    #[test]
    fn redirect_header() {
        let headers = "HTTP/1.1 302 Found\r\nLocation: https://github.com/a/b/releases/tag/v1.2\r\n\r\n";
        assert_eq!(tag_from_headers(headers).as_deref(), Some("v1.2"));
        // No releases yet: GitHub redirects to the plain list.
        assert_eq!(tag_from_headers("location: https://github.com/a/b/releases\r\n"), None);
    }
}
