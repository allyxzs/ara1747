use crate::nucleo::{build, clock, demo_input};
/// Deterministic multi-leg route chart of the demo race.
pub fn grafico_svg() -> String {
    let r = build(demo_input());
    let colors = ["#f87171", "#fbbf24", "#38bdf8"];
    let pts: [(f64, f64); 9] = [(60.0,330.0),(150.0,240.0),(240.0,285.0),(330.0,175.0),
        (420.0,220.0),(505.0,125.0),(585.0,170.0),(660.0,95.0),(705.0,130.0)];
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 420\"><rect width=\"760\" height=\"420\" rx=\"24\" fill=\"#160709\"/><text x=\"36\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#fff1f2\">ARA 1747 — Adventure race route</text>");
    s += &format!("<text x=\"36\" y=\"86\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#e8a7ae\">{:.0} km · total {} · buffer {} before cutoff · team of {}</text>",
        r.distance_km, clock(r.total_min), clock(r.buffer_min), r.team);
    let total_km: f64 = r.legs.iter().map(|l| l.km).sum();
    let mut acc = 0.0;
    for (i, leg) in r.legs.iter().enumerate() {
        let a = acc / total_km;
        acc += leg.km;
        let b = acc / total_km;
        let i0 = (a * 8.0).round() as usize;
        let i1 = ((b * 8.0).round() as usize).max(i0 + 1).min(8);
        let sub: Vec<String> = pts[i0..=i1].iter().map(|p| format!("{:.0},{:.0}", p.0, p.1)).collect();
        let mid = pts[(i0 + i1) / 2];
        s += &format!("<polyline fill=\"none\" stroke=\"{}\" stroke-width=\"10\" stroke-linecap=\"round\" stroke-linejoin=\"round\" points=\"{}\"/>",
            colors[i], sub.join(" "));
        s += &format!("<text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"16\" font-weight=\"800\" fill=\"{}\" text-anchor=\"middle\">{} {:.0} km · {}</text>",
            mid.0, mid.1 - 24.0, colors[i], leg.key, leg.km, clock(leg.minutes));
    }
    for p in pts {
        s += &format!("<circle cx=\"{:.0}\" cy=\"{:.0}\" r=\"6\" fill=\"#fff1f2\" stroke=\"#f87171\" stroke-width=\"2\"/>", p.0, p.1);
    }
    s += "<text x=\"36\" y=\"392\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#e8a7ae\">trek → bike → paddle · two transitions · checkpoints every ~10 km</text></svg>\n";
    s
}
