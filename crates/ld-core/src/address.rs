//! Turns whatever was typed (or pasted) into the address line into
//! something to load: either a URL, or a Google search.

/// Where the address line wants to go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    Url {
        /// What the webview should load.
        url: String,
        /// What the address line shows afterwards (short, human).
        display: String,
    },
    Search {
        query: String,
        /// The Google results URL.
        url: String,
    },
}

const GOOGLE_SEARCH: &str = "https://www.google.com/search?q=";

/// Resolves typed input. Returns `None` for empty or whitespace input.
pub fn resolve(input: &str) -> Option<Destination> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }

    if let Some(url) = as_url(input) {
        let display = display_for(&url);
        return Some(Destination::Url { url, display });
    }

    Some(Destination::Search {
        query: input.to_string(),
        url: format!("{GOOGLE_SEARCH}{}", encode_query(input)),
    })
}

/// Does this look like something to load rather than something to search?
fn as_url(input: &str) -> Option<String> {
    if input.contains(char::is_whitespace) {
        return None;
    }

    let lower = input.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Some(input.to_string());
    }

    // Local addresses: localhost, 192.168.1.5:8080, [::1]:8080
    let host_part = input.split(['/', '?', '#']).next().unwrap_or(input);
    let host = host_part
        .rsplit_once(':')
        .map(|(host, port)| {
            if port.chars().all(|c| c.is_ascii_digit()) {
                host
            } else {
                host_part
            }
        })
        .unwrap_or(host_part);

    if host.eq_ignore_ascii_case("localhost")
        || host.parse::<std::net::IpAddr>().is_ok()
        || host.trim_start_matches('[').trim_end_matches(']').parse::<std::net::Ipv6Addr>().is_ok()
    {
        return Some(format!("http://{input}"));
    }

    // A dotted name with a plausible last label, e.g. example.com or
    // docs.rs/serde?search=1
    if host.contains('.') {
        let last = host.rsplit('.').next().unwrap_or("");
        let plausible_tld = last.len() >= 2 && last.chars().all(|c| c.is_ascii_alphabetic());
        if plausible_tld && !host.starts_with('.') && !host.ends_with('.') {
            return Some(format!("https://{input}"));
        }
    }

    None
}

/// Short form for the address line: no scheme, no `www.`.
fn display_for(url: &str) -> String {
    let mut shown = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url)
        .to_string();

    if let Some(rest) = shown.strip_prefix("www.") {
        shown = rest.to_string();
    }

    shown
}

/// Percent-encodes for a query string. Space becomes `+`, everything
/// that is not unreserved becomes `%XX`.
fn encode_query(query: &str) -> String {
    let mut out = String::with_capacity(query.len());
    for byte in query.bytes() {
        match byte {
            b' ' => out.push('+'),
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(input: &str) -> (String, String) {
        match resolve(input) {
            Some(Destination::Url { url, display }) => (url, display),
            other => panic!("expected a URL for {input:?}, got {other:?}"),
        }
    }

    fn search(input: &str) -> (String, String) {
        match resolve(input) {
            Some(Destination::Search { query, url }) => (query, url),
            other => panic!("expected a search for {input:?}, got {other:?}"),
        }
    }

    #[test]
    fn empty_input_goes_nowhere() {
        assert_eq!(resolve("   "), None);
        assert_eq!(resolve(""), None);
    }

    #[test]
    fn full_urls_are_kept() {
        assert_eq!(url("https://example.com/a?b=1").0, "https://example.com/a?b=1");
        assert_eq!(url("http://example.com").0, "http://example.com");
    }

    #[test]
    fn bare_domains_get_https() {
        assert_eq!(url("example.com").0, "https://example.com");
        assert_eq!(url("docs.rs/serde").0, "https://docs.rs/serde");
    }

    #[test]
    fn local_addresses_get_http() {
        assert_eq!(url("localhost:8080").0, "http://localhost:8080");
        assert_eq!(url("192.168.1.5").0, "http://192.168.1.5");
        assert_eq!(url("127.0.0.1:3000/app").0, "http://127.0.0.1:3000/app");
    }

    #[test]
    fn display_drops_scheme_and_www() {
        assert_eq!(url("https://www.example.com/x").1, "example.com/x");
        assert_eq!(url("http://example.com/").1, "example.com/");
    }

    #[test]
    fn words_become_a_google_search() {
        let (query, url) = search("little dove browser");
        assert_eq!(query, "little dove browser");
        assert_eq!(url, "https://www.google.com/search?q=little+dove+browser");
    }

    #[test]
    fn a_sentence_with_a_dot_is_still_a_search() {
        let (query, _) = search("what is rust.rs");
        assert_eq!(query, "what is rust.rs");
    }

    #[test]
    fn nothing_plausible_is_a_tld() {
        let (_, url) = search("version 1.2");
        assert!(url.starts_with("https://www.google.com/search?q="));
    }

    #[test]
    fn special_characters_are_encoded() {
        let (_, url) = search("café & dove#1");
        assert_eq!(url, "https://www.google.com/search?q=caf%C3%A9+%26+dove%231");
    }
}
