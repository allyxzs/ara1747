//! Adventure-race core: three legs (trek/bike/paddle) at mixed-terrain
//! speeds, two transitions that grow slightly with team size, cutoff
//! buffer, checkpoints, water and calorie estimates per person.
//! Local only, standard library only.

#[derive(Debug, Clone, Copy)]
pub struct Input {
    pub trek_km: f64,
    pub bike_km: f64,
    pub paddle_km: f64,
    pub team_size: f64,
    pub transition_min: f64,
    pub cutoff_h: f64,
}

#[derive(Debug, Clone)]
pub struct Leg {
    pub key: &'static str,
    pub km: f64,
    pub minutes: f64,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub legs: Vec<Leg>,
    pub team: i64,
    pub distance_km: f64,
    pub total_min: f64,
    pub transition_min_total: f64,
    pub buffer_min: f64,
    pub avg_kmh: f64,
    pub checkpoints: i64,
    pub water_l: f64,
    pub kcal: f64,
    pub readiness: f64,
    pub recommendation: &'static str,
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v.is_nan() { lo } else { v.max(lo).min(hi) }
}

pub fn clock(minutes: f64) -> String {
    let m = minutes.max(0.0).round() as i64;
    format!("{}:{:02}", m / 60, m % 60)
}

pub fn build(input: Input) -> Report {
    let trek = clamp(input.trek_km, 0.0, 300.0);
    let bike = clamp(input.bike_km, 0.0, 600.0);
    let paddle = clamp(input.paddle_km, 0.0, 300.0);
    let team = clamp(input.team_size, 1.0, 8.0).round() as i64;
    let transition_each = clamp(input.transition_min, 0.0, 180.0);
    let cutoff_h = clamp(input.cutoff_h, 1.0, 96.0);
    // Mixed-terrain reference speeds (km/h).
    let legs = vec![
        Leg { key: "trek", km: trek, minutes: trek / 5.5 * 60.0 },
        Leg { key: "bike", km: bike, minutes: bike / 18.0 * 60.0 },
        Leg { key: "paddle", km: paddle, minutes: paddle / 7.0 * 60.0 },
    ];
    // Two transitions; each extra teammate beyond a pair adds 5%.
    let team_factor = 1.0 + 0.05 * (team - 2).max(0) as f64;
    let transition_min_total = 2.0 * transition_each * team_factor;
    let moving: f64 = legs.iter().map(|l| l.minutes).sum();
    let total_min = moving + transition_min_total;
    let distance_km = trek + bike + paddle;
    let buffer_min = cutoff_h * 60.0 - total_min;
    let avg_kmh = if total_min > 0.0 { distance_km / (total_min / 60.0) } else { 0.0 };
    let checkpoints = (distance_km / 10.0).ceil() as i64;
    let water_l = 0.55 * total_min / 60.0;
    let kcal = trek * 62.0 + bike * 28.0 + paddle * 45.0;
    let readiness = clamp(
        60.0 + buffer_min / 60.0 * 8.0 - (total_min / 60.0 - 8.0).max(0.0) * 2.0,
        0.0, 100.0,
    );
    let recommendation = if buffer_min < 0.0 {
        "over_cutoff"
    } else if buffer_min < 60.0 {
        "tight"
    } else if buffer_min < cutoff_h * 60.0 * 0.25 {
        "steady"
    } else {
        "comfortable"
    };
    Report { legs, team, distance_km, total_min, transition_min_total, buffer_min,
             avg_kmh, checkpoints, water_l, kcal, readiness, recommendation }
}

pub fn demo_input() -> Input {
    Input { trek_km: 24.0, bike_km: 62.0, paddle_km: 18.0,
            team_size: 4.0, transition_min: 12.0, cutoff_h: 12.0 }
}

fn number_after(text: &str, key: &str, fallback: f64) -> f64 {
    let Some(pos) = text.find(key) else { return fallback };
    let rest = &text[pos + key.len()..];
    let Some(colon) = rest.find(':') else { return fallback };
    let tail = rest[colon + 1..].trim_start();
    let mut end = 0;
    for (i, c) in tail.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' { end = i + c.len_utf8(); } else { break; }
    }
    tail[..end].parse().unwrap_or(fallback)
}

pub fn parse_input(text: &str) -> Input {
    let d = demo_input();
    Input {
        trek_km: number_after(text, "trek_km", d.trek_km),
        bike_km: number_after(text, "bike_km", d.bike_km),
        paddle_km: number_after(text, "paddle_km", d.paddle_km),
        team_size: number_after(text, "team_size", d.team_size),
        transition_min: number_after(text, "transition_min", d.transition_min),
        cutoff_h: number_after(text, "cutoff_h", d.cutoff_h),
    }
}

pub fn report_json(r: &Report) -> String {
    let legs: Vec<String> = r.legs.iter()
        .map(|l| format!("{{\"k\":\"{}\",\"km\":{:.1},\"min\":{:.0}}}", l.key, l.km, l.minutes))
        .collect();
    format!(
        "{{\"metrics\":[{{\"k\":\"total\",\"v\":\"{}\"}},{{\"k\":\"distance\",\"v\":\"{:.0}\"}},{{\"k\":\"buffer\",\"v\":\"{}\"}},{{\"k\":\"avg\",\"v\":\"{:.1}\"}}],\
\"rows\":[{{\"k\":\"leg_trek\",\"v\":\"{}\"}},{{\"k\":\"leg_bike\",\"v\":\"{}\"}},{{\"k\":\"leg_paddle\",\"v\":\"{}\"}},\
{{\"k\":\"transitions\",\"v\":\"{:.0} min\"}},{{\"k\":\"checkpoints\",\"v\":\"{}\"}},{{\"k\":\"water\",\"v\":\"{:.1} L\"}},\
{{\"k\":\"kcal\",\"v\":\"{:.0}\"}},{{\"k\":\"readiness\",\"v\":\"{:.0}\"}},{{\"k\":\"recommendation\",\"v\":\"@rec_{}\"}}],\
\"legs\":[{}],\"team\":{}}}",
        clock(r.total_min), r.distance_km, clock(r.buffer_min), r.avg_kmh,
        clock(r.legs[0].minutes), clock(r.legs[1].minutes), clock(r.legs[2].minutes),
        r.transition_min_total, r.checkpoints, r.water_l, r.kcal, r.readiness,
        r.recommendation, legs.join(","), r.team)
}

pub fn demo_json() -> String { report_json(&build(demo_input())) }
