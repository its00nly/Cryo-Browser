/// A small built-in list of common ad/tracker domains. Not exhaustive —
/// intended as a lightweight first line of defense, not a full replacement
/// for uBlock-style filter lists.
const BLOCKED_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "facebook.com/tr",
    "connect.facebook.net",
    "scorecardresearch.com",
    "adnxs.com",
    "outbrain.com",
    "taboola.com",
    "criteo.com",
    "quantserve.com",
    "pubmatic.com",
    "rubiconproject.com",
    "amazon-adsystem.com",
    "moatads.com",
    "adroll.com",
];

pub fn is_blocked(url: &str) -> bool {
    let lower = url.to_lowercase();
    BLOCKED_DOMAINS.iter().any(|d| lower.contains(d))
}
