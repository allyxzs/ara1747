use ara1747::grafico::grafico_svg;
use ara1747::nucleo::{build, clock, demo_input, parse_input, Input};
use ara1747::web::{handle, health_json, PAGE};

#[test]
fn demo_totals() {
    let r = build(demo_input());
    assert_eq!(r.distance_km, 104.0);
    assert_eq!(clock(r.total_min), "10:49");
    assert_eq!(clock(r.buffer_min), "1:11");
    assert_eq!(r.recommendation, "steady");
}
#[test]
fn leg_times() {
    let r = build(demo_input());
    assert_eq!(clock(r.legs[0].minutes), "4:22");
    assert_eq!(clock(r.legs[1].minutes), "3:27");
    assert_eq!(clock(r.legs[2].minutes), "2:34");
}
#[test]
fn transitions_grow_with_team() {
    let mut a = demo_input(); a.team_size = 2.0;
    let mut b = demo_input(); b.team_size = 6.0;
    assert!(build(b).transition_min_total > build(a).transition_min_total);
    assert_eq!(build(a).transition_min_total, 24.0);
}
#[test]
fn over_cutoff_flagged() {
    let mut i = demo_input(); i.cutoff_h = 8.0;
    let r = build(i);
    assert!(r.buffer_min < 0.0);
    assert_eq!(r.recommendation, "over_cutoff");
}
#[test]
fn comfortable_buffer() {
    let mut i = demo_input(); i.cutoff_h = 24.0;
    assert_eq!(build(i).recommendation, "comfortable");
}
#[test]
fn checkpoints_and_water() {
    let r = build(demo_input());
    assert_eq!(r.checkpoints, 11);
    assert!((r.water_l - 6.0).abs() < 0.1);
    assert_eq!(r.kcal, 4034.0);
}
#[test]
fn clamps_inputs() {
    let r = build(Input { trek_km: -5.0, bike_km: 9999.0, paddle_km: 0.0,
                          team_size: 99.0, transition_min: -1.0, cutoff_h: 0.0 });
    assert_eq!(r.team, 8);
    assert_eq!(r.legs[0].km, 0.0);
    assert_eq!(r.legs[1].km, 600.0);
}
#[test]
fn parses_example_json() {
    let i = parse_input("{\"trek_km\": 10, \"bike_km\": 40, \"paddle_km\": 12, \"team_size\": 3, \"transition_min\": 10, \"cutoff_h\": 10}");
    assert_eq!(i.trek_km, 10.0);
    assert_eq!(i.team_size, 3.0);
    assert_eq!(build(i).distance_km, 62.0);
}
#[test]
fn health_and_routes() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1747\",\"porta\":17470}");
    assert_eq!(handle("GET", "/api/health", "").0, 200);
    assert!(handle("GET", "/api/demo", "").2.contains("\"legs\""));
    assert_eq!(handle("POST", "/api/plan", "{\"trek_km\":10}").0, 200);
    assert_eq!(handle("GET", "/nope", "").0, 404);
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("ARA 1747"));
}
#[test]
fn page_is_trilingual() {
    for marker in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "ara1747-lang", "\"en\":", "\"pt\":", "\"es\":"] {
        assert!(PAGE.contains(marker), "missing {marker}");
    }
    // Same key set in all three dictionaries: each key appears 3 times.
    for key in ["\"title\":", "\"subtitle\":", "\"checklist\":", "\"rec_steady\":", "\"chk6\":"] {
        assert_eq!(PAGE.matches(key).count(), 3, "key {key} not in all 3 languages");
    }
    assert!(PAGE.contains("127.0.0.1:17470"));
}
#[test]
fn readmes_exist_and_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {f}"));
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{f} links");
        assert!(text.contains("assets/demo.gif"), "{f} demo gif");
    }
}
