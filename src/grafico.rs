use crate::nucleo::{assess, Station};

/// Item scores (0-100) for the worst demo station, deterministic byte-for-byte.
/// Bars are lime when good and warm up as severity grows, like a spirit level
/// drifting off centre.
pub fn chart_svg(stations: &[Station]) -> String {
    let s = assess(stations).expect("demo stations are valid");
    let a = &s.ranking[0];
    let labels = [
        ("screen_height", "Screen height"),
        ("screen_distance", "Screen distance"),
        ("elbows", "Elbows"),
        ("feet", "Feet supported"),
        ("lumbar", "Lower-back support"),
        ("wrists", "Wrists"),
        ("chair", "Chair height"),
        ("desk", "Desk height"),
    ];
    let color = |sev: &str| match sev {
        "good" => "#a3e635",
        "minor" => "#facc15",
        "moderate" => "#fb923c",
        _ => "#f87171",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 560\" role=\"img\" aria-label=\"Posture item scores\">\n");
    out.push_str("<rect width=\"880\" height=\"560\" fill=\"#0a1206\"/>");
    out.push_str(&format!(
        "<text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#f7fee7\">ARA 1131 — Posture score by item (0-100)</text>\n<text x=\"40\" y=\"74\" font-family=\"monospace\" font-size=\"15\" fill=\"#bef264\">{} · overall {:.1} · {}</text>\n",
        a.name, a.overall, a.level
    ));
    for (i, (key, label)) in labels.iter().enumerate() {
        let it = a.items.iter().find(|x| x.key == *key).unwrap();
        let y = 104 + i * 54;
        let w = it.score / 100.0 * 460.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#d9f99d\">{}</text>",
            y + 20,
            label
        ));
        out.push_str(&format!(
            "<rect x=\"250\" y=\"{}\" width=\"460\" height=\"28\" rx=\"14\" fill=\"#ffffff\" fill-opacity=\"0.08\"/>",
            y
        ));
        out.push_str(&format!(
            "<rect x=\"250\" y=\"{}\" width=\"{:.1}\" height=\"28\" rx=\"14\" fill=\"{}\"/>",
            y,
            w,
            color(it.severity)
        ));
        out.push_str(&format!(
            "<text x=\"724\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.1} {}</text>\n",
            y + 20,
            it.score,
            it.severity
        ));
    }
    out.push_str("</svg>\n");
    out
}
