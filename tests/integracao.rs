use ara1535::core::{analyze, parse_input};
use ara1535::dates::{add_months, fmt_date, parse_date};
use ara1535::grafico::chart_svg;
use ara1535::web::PAGE;
use ara1535::{demo_summary, DEMO_JSON};

#[test]
fn demo_active_points() {
    let s = demo_summary();
    assert_eq!(s.headline, "19 pts");
    assert_eq!(s.status, "watch");
}
#[test]
fn expired_excluded_and_forecast() {
    let s = demo_summary();
    assert!(s.metrics.iter().any(|m| m.label == "Expired points" && m.value == "5"));
    assert!(s.metrics.iter().any(|m| m.label == "Next expiry" && m.value == "2027-03-10"));
    assert!(s.metrics.iter().any(|m| m.label == "Zero points on" && m.value == "2027-11-30"));
}
#[test]
fn critical_at_limit() {
    let raw = DEMO_JSON.replace("\"limit\": 20", "\"limit\": 19");
    let s = analyze(&parse_input(&raw).unwrap()).unwrap();
    assert_eq!(s.status, "critical");
}
#[test]
fn date_math() {
    assert_eq!(fmt_date(add_months(parse_date("2026-01-31").unwrap(), 1)), "2026-02-28");
    assert_eq!(fmt_date(parse_date("2026-12-18").unwrap() + 1), "2026-12-19");
}
#[test]
fn invalid_rejected() {
    assert!(parse_input("{}").is_err());
    assert!(parse_input(&DEMO_JSON.replace("2026-03-10", "10/03/2026")).is_err());
}
#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_summary()), chart_svg(&demo_summary()));
}
#[test]
fn trilingual_page_and_readmes() {
    for want in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1535-lang"] {
        assert!(PAGE.contains(want), "page missing {}", want);
    }
    let keys = |seg: &str| -> std::collections::HashSet<String> {
        seg.match_indices("\":").filter_map(|(i, _)| {
            let start = seg[..i].rfind('"')? + 1;
            let k = &seg[start..i];
            if k.chars().all(|c| c.is_ascii_lowercase() || c == '_') && !k.is_empty() {
                Some(k.to_string())
            } else { None }
        }).collect()
    };
    let (before, after) = PAGE.split_once("\"pt\": {").unwrap();
    let (pt, es) = after.split_once("\"es\": {").unwrap();
    for k in keys(before) {
        if ["en", "pt", "es"].contains(&k.as_str()) { continue; }
        assert!(keys(pt).contains(&k), "pt missing {}", k);
        assert!(keys(es).contains(&k), "es missing {}", k);
    }
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(text.contains(link), "{} missing {}", f, link);
        }
    }
}
