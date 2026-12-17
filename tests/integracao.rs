use ara1131::grafico::chart_svg;
use ara1131::json::parse_stations;
use ara1131::nucleo::{assess, band_score, demo_stations, level, overall, severity, summary_json};
use ara1131::web::PAGE;

#[test]
fn demo_ranking_worst_first() {
    let s = assess(&demo_stations()).unwrap();
    assert_eq!(s.count, 3);
    assert_eq!(s.worst, "Laptop on kitchen table");
    assert_eq!(s.ranking[0].overall, 64.2);
    assert_eq!(s.ranking[2].overall, 100.0);
    assert_eq!(s.needs_attention, 1);
    assert!(s.ranking[2].adjustments.is_empty());
}

#[test]
fn band_and_labels() {
    assert_eq!(band_score(65.0, 50.0, 80.0, 20.0, 130.0), 100.0);
    assert_eq!(band_score(20.0, 50.0, 80.0, 20.0, 130.0), 0.0);
    assert_eq!(band_score(35.0, 50.0, 80.0, 20.0, 130.0), 50.0);
    assert_eq!(severity(90.0), "good");
    assert_eq!(severity(70.0), "minor");
    assert_eq!(severity(50.0), "moderate");
    assert_eq!(severity(10.0), "high");
    assert_eq!(level(95.0), "great");
    assert_eq!(level(80.0), "good");
    assert_eq!(level(60.0), "fair");
    assert_eq!(level(30.0), "poor");
}

#[test]
fn advice_directions_and_priority() {
    let s = assess(&demo_stations()).unwrap();
    let kitchen = &s.ranking[0];
    // Worst item first: screen far too low.
    assert_eq!(kitchen.adjustments[0].advice, "raise_screen");
    assert_eq!(kitchen.adjustments[1].advice, "add_lumbar_support");
    for w in kitchen.adjustments.windows(2) {
        assert!(w[0].score <= w[1].score);
    }
    let studio = &s.ranking[1];
    let codes: Vec<&str> = studio.adjustments.iter().map(|a| a.advice).collect();
    assert!(codes.contains(&"lower_screen"));
    assert!(codes.contains(&"bring_screen_closer"));
    assert_eq!(overall(&demo_stations()[0]), 100.0);
    assert_eq!(kitchen.items.len(), 8);
}

#[test]
fn errors() {
    assert!(assess(&[]).is_err());
    let mut bad = demo_stations();
    bad[0].screen_distance_cm = 500.0;
    assert!(assess(&bad).is_err());
    assert!(parse_stations("{}").is_err());
    assert!(parse_stations("{\"stations\":[{\"station\":\"x\"}]}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/estacao.json").unwrap();
    let stations = parse_stations(&raw).unwrap();
    assert_eq!(stations.len(), 3);
    let s = assess(&stations).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"worst\":\"Laptop on kitchen table\""));
    assert!(j.contains("\"advice\":\"raise_screen\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_stations()), chart_svg(&demo_stations()));
    assert!(chart_svg(&demo_stations()).contains("Screen height"));
    assert!(chart_svg(&demo_stations()).contains("64.2"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1131-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
        "not medical advice", "não é aconselhamento médico", "no es consejo médico",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same key set in the three dictionaries: each key appears exactly 3x.
    for key in [
        "title", "subtitle", "level_title", "diagram", "bubble_caption", "plumb_caption",
        "stations", "items", "adjustments", "try", "tryhint", "station_name", "analyze",
        "overall", "score", "good", "minor", "moderate", "high", "great", "fair", "poor",
        "keep_all", "ok", "err", "limits",
        "screen_height", "screen_distance", "elbows", "feet", "lumbar", "wrists", "chair",
        "desk", "lower_screen", "raise_screen", "keep_screen_height", "move_screen_away",
        "bring_screen_closer", "keep_screen_distance", "open_elbows", "close_elbows",
        "keep_elbows", "add_footrest", "keep_feet", "add_lumbar_support", "keep_lumbar",
        "straighten_wrists", "keep_wrists", "raise_chair", "lower_chair", "keep_chair",
        "lower_desk", "raise_desk", "keep_desk",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg", "11310"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
    // Health disclaimer present in all three languages.
    assert!(std::fs::read_to_string("README.md").unwrap().contains("not medical advice"));
    assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("não é aconselhamento médico"));
    assert!(std::fs::read_to_string("README.es.md").unwrap().contains("no es consejo médico"));
}
