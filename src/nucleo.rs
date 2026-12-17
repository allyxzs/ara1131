//! Core of ARA 1131 Posture Guide: plain-language workstation ergonomics.
//!
//! Each workstation measurement is scored 0-100 against a simple comfort
//! band. Adjustments are prioritised worst-first with a severity label.
//! This is general guidance in simple language only: it is NOT medical
//! advice and NOT a professional ergonomic assessment.

#[derive(Debug, Clone, PartialEq)]
pub struct Station {
    pub name: String,
    /// How far the top of the screen sits below eye level, cm
    /// (negative = top of screen is above the eyes).
    pub screen_top_below_eye_cm: f64,
    /// Eye-to-screen distance, cm.
    pub screen_distance_cm: f64,
    /// Elbow angle while typing, degrees.
    pub elbow_angle_deg: f64,
    /// Gap between feet and floor/footrest, cm (0 = feet flat).
    pub feet_gap_cm: f64,
    /// Gap between lower back and chair back, cm (0 = supported).
    pub lumbar_gap_cm: f64,
    /// Wrist bend away from neutral (straight), degrees.
    pub wrist_angle_deg: f64,
    /// Knee angle while seated, degrees (proxy for chair height).
    pub knee_angle_deg: f64,
    /// Desk surface height relative to elbow height, cm
    /// (positive = desk above elbows).
    pub desk_above_elbow_cm: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub key: &'static str,
    pub value: f64,
    pub score: f64, // 0-100
    pub severity: &'static str, // good|minor|moderate|high
    pub advice: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub name: String,
    pub overall: f64, // 0-100
    pub level: &'static str, // great|good|fair|poor
    pub items: Vec<Item>,
    /// Prioritised adjustments, worst first (only items scoring < 85).
    pub adjustments: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_overall: f64,
    pub needs_attention: usize,
    pub worst: String,
    pub ranking: Vec<Assessment>, // worst first
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// Score 100 inside [ideal_lo, ideal_hi], fading linearly to 0 at the
/// outer limits. Simple and explainable on purpose.
pub fn band_score(v: f64, ideal_lo: f64, ideal_hi: f64, zero_lo: f64, zero_hi: f64) -> f64 {
    let s = if v >= ideal_lo && v <= ideal_hi {
        100.0
    } else if v < ideal_lo {
        if v <= zero_lo {
            0.0
        } else {
            (v - zero_lo) / (ideal_lo - zero_lo) * 100.0
        }
    } else if v >= zero_hi {
        0.0
    } else {
        (zero_hi - v) / (zero_hi - ideal_hi) * 100.0
    };
    round1(s.clamp(0.0, 100.0))
}

pub fn severity(score: f64) -> &'static str {
    if score >= 85.0 {
        "good"
    } else if score >= 65.0 {
        "minor"
    } else if score >= 40.0 {
        "moderate"
    } else {
        "high"
    }
}

pub fn level(overall: f64) -> &'static str {
    if overall >= 90.0 {
        "great"
    } else if overall >= 75.0 {
        "good"
    } else if overall >= 55.0 {
        "fair"
    } else {
        "poor"
    }
}

/// The eight scored items, in display order, with weights summing to 1.
pub fn items_for(s: &Station) -> Vec<(Item, f64)> {
    let mk = |key, value, score, advice| {
        (
            Item { key, value, score, severity: severity(score), advice },
            0.0,
        )
    };
    let mut out = vec![
        mk(
            "screen_height",
            s.screen_top_below_eye_cm,
            band_score(s.screen_top_below_eye_cm, 0.0, 15.0, -30.0, 45.0),
            if s.screen_top_below_eye_cm < 0.0 {
                "lower_screen"
            } else if s.screen_top_below_eye_cm > 15.0 {
                "raise_screen"
            } else {
                "keep_screen_height"
            },
        ),
        mk(
            "screen_distance",
            s.screen_distance_cm,
            band_score(s.screen_distance_cm, 50.0, 80.0, 20.0, 130.0),
            if s.screen_distance_cm < 50.0 {
                "move_screen_away"
            } else if s.screen_distance_cm > 80.0 {
                "bring_screen_closer"
            } else {
                "keep_screen_distance"
            },
        ),
        mk(
            "elbows",
            s.elbow_angle_deg,
            band_score(s.elbow_angle_deg, 90.0, 110.0, 50.0, 150.0),
            if s.elbow_angle_deg < 90.0 {
                "open_elbows"
            } else if s.elbow_angle_deg > 110.0 {
                "close_elbows"
            } else {
                "keep_elbows"
            },
        ),
        mk(
            "feet",
            s.feet_gap_cm,
            band_score(s.feet_gap_cm, 0.0, 1.0, -1.0, 15.0),
            if s.feet_gap_cm > 1.0 { "add_footrest" } else { "keep_feet" },
        ),
        mk(
            "lumbar",
            s.lumbar_gap_cm,
            band_score(s.lumbar_gap_cm, 0.0, 3.0, -1.0, 18.0),
            if s.lumbar_gap_cm > 3.0 { "add_lumbar_support" } else { "keep_lumbar" },
        ),
        mk(
            "wrists",
            s.wrist_angle_deg,
            band_score(s.wrist_angle_deg, 0.0, 10.0, -1.0, 45.0),
            if s.wrist_angle_deg > 10.0 { "straighten_wrists" } else { "keep_wrists" },
        ),
        mk(
            "chair",
            s.knee_angle_deg,
            band_score(s.knee_angle_deg, 90.0, 110.0, 55.0, 150.0),
            if s.knee_angle_deg < 90.0 {
                "raise_chair"
            } else if s.knee_angle_deg > 110.0 {
                "lower_chair"
            } else {
                "keep_chair"
            },
        ),
        mk(
            "desk",
            s.desk_above_elbow_cm,
            band_score(s.desk_above_elbow_cm, -2.0, 3.0, -18.0, 18.0),
            if s.desk_above_elbow_cm > 3.0 {
                "lower_desk"
            } else if s.desk_above_elbow_cm < -2.0 {
                "raise_desk"
            } else {
                "keep_desk"
            },
        ),
    ];
    let weights = [0.16, 0.14, 0.14, 0.10, 0.14, 0.12, 0.10, 0.10];
    for (i, w) in weights.iter().enumerate() {
        out[i].1 = *w;
    }
    out
}

pub fn overall(s: &Station) -> f64 {
    round1(items_for(s).iter().map(|(it, w)| it.score * w).sum())
}

fn validate(s: &Station) -> Result<(), String> {
    if s.name.is_empty() {
        return Err("station without name".into());
    }
    let ranges = [
        ("screen_top_below_eye_cm", s.screen_top_below_eye_cm, -60.0, 80.0),
        ("screen_distance_cm", s.screen_distance_cm, 10.0, 200.0),
        ("elbow_angle_deg", s.elbow_angle_deg, 20.0, 180.0),
        ("feet_gap_cm", s.feet_gap_cm, 0.0, 40.0),
        ("lumbar_gap_cm", s.lumbar_gap_cm, 0.0, 40.0),
        ("wrist_angle_deg", s.wrist_angle_deg, 0.0, 90.0),
        ("knee_angle_deg", s.knee_angle_deg, 20.0, 180.0),
        ("desk_above_elbow_cm", s.desk_above_elbow_cm, -40.0, 40.0),
    ];
    for (field, v, lo, hi) in ranges {
        if !(lo..=hi).contains(&v) {
            return Err(format!("{} out of range in {}", field, s.name));
        }
    }
    Ok(())
}

pub fn assess(stations: &[Station]) -> Result<Summary, String> {
    if stations.is_empty() {
        return Err("no stations".into());
    }
    let mut ranking = Vec::new();
    for s in stations {
        validate(s)?;
        let items: Vec<Item> = items_for(s).into_iter().map(|(it, _)| it).collect();
        let score = overall(s);
        let mut adjustments: Vec<Item> =
            items.iter().filter(|it| it.score < 85.0).cloned().collect();
        adjustments.sort_by(|a, b| a.score.partial_cmp(&b.score).unwrap());
        ranking.push(Assessment {
            name: s.name.clone(),
            overall: score,
            level: level(score),
            items,
            adjustments,
        });
    }
    ranking.sort_by(|a, b| a.overall.partial_cmp(&b.overall).unwrap());
    let mean = round1(ranking.iter().map(|a| a.overall).sum::<f64>() / ranking.len() as f64);
    Ok(Summary {
        count: ranking.len(),
        mean_overall: mean,
        needs_attention: ranking.iter().filter(|a| a.overall < 75.0).count(),
        worst: ranking[0].name.clone(),
        ranking,
    })
}

/// Deterministic fictional demo workstations (reference date 2026-12-17).
pub fn demo_stations() -> Vec<Station> {
    vec![
        Station {
            name: "Home office — Ana".into(),
            screen_top_below_eye_cm: 8.0,
            screen_distance_cm: 65.0,
            elbow_angle_deg: 98.0,
            feet_gap_cm: 0.0,
            lumbar_gap_cm: 2.0,
            wrist_angle_deg: 6.0,
            knee_angle_deg: 100.0,
            desk_above_elbow_cm: 1.0,
        },
        Station {
            name: "Laptop on kitchen table".into(),
            screen_top_below_eye_cm: 32.0,
            screen_distance_cm: 42.0,
            elbow_angle_deg: 78.0,
            feet_gap_cm: 4.0,
            lumbar_gap_cm: 11.0,
            wrist_angle_deg: 24.0,
            knee_angle_deg: 84.0,
            desk_above_elbow_cm: 7.0,
        },
        Station {
            name: "Studio desk".into(),
            screen_top_below_eye_cm: -6.0,
            screen_distance_cm: 92.0,
            elbow_angle_deg: 118.0,
            feet_gap_cm: 0.0,
            lumbar_gap_cm: 5.0,
            wrist_angle_deg: 14.0,
            knee_angle_deg: 116.0,
            desk_above_elbow_cm: -5.0,
        },
    ]
}

fn item_json(it: &Item) -> String {
    format!(
        "{{\"key\":\"{}\",\"value\":{},\"score\":{},\"severity\":\"{}\",\"advice\":\"{}\"}}",
        it.key, it.value, it.score, it.severity, it.advice
    )
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|a| {
            let its: Vec<String> = a.items.iter().map(item_json).collect();
            let adj: Vec<String> = a.adjustments.iter().map(item_json).collect();
            format!(
                "{{\"station\":\"{}\",\"overall\":{},\"level\":\"{}\",\"items\":[{}],\"adjustments\":[{}]}}",
                crate::json::escape(&a.name),
                a.overall,
                a.level,
                its.join(","),
                adj.join(",")
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1131\",\"date\":\"2026-12-17\",\"count\":{},\"mean_overall\":{},\"needs_attention\":{},\"worst\":\"{}\",\"ranking\":[{}]}}",
        s.count,
        s.mean_overall,
        s.needs_attention,
        crate::json::escape(&s.worst),
        items.join(",")
    )
}
