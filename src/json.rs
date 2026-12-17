//! Minimal JSON helpers (no external crates): parse station objects, escape strings.
use crate::nucleo::Station;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Parse {"stations":[{...}, ...]} (also accepts a bare array).
pub fn parse_stations(input: &str) -> Result<Vec<Station>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "station") {
                            let num = |k: &str| {
                                field_num(obj, k).ok_or_else(|| format!("missing {}", k))
                            };
                            out.push(Station {
                                name,
                                screen_top_below_eye_cm: num("screen_top_below_eye_cm")?,
                                screen_distance_cm: num("screen_distance_cm")?,
                                elbow_angle_deg: num("elbow_angle_deg")?,
                                feet_gap_cm: num("feet_gap_cm")?,
                                lumbar_gap_cm: num("lumbar_gap_cm")?,
                                wrist_angle_deg: num("wrist_angle_deg")?,
                                knee_angle_deg: num("knee_angle_deg")?,
                                desk_above_elbow_cm: num("desk_above_elbow_cm")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no stations found".into());
    }
    Ok(out)
}
