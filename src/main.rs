use ara1747::grafico::grafico_svg;
use ara1747::nucleo::{build, clock, demo_input, parse_input, Report};
use ara1747::web::serve;
use std::process::ExitCode;

fn print_report(r: &Report) {
    for leg in &r.legs {
        println!("leg {:<7} {:>5.1} km  {}", leg.key, leg.km, clock(leg.minutes));
    }
    println!("total {:.1} km in {} | avg {:.1} km/h | transitions {:.0} min | buffer {} before cutoff",
        r.distance_km, clock(r.total_min), r.avg_kmh, r.transition_min_total, clock(r.buffer_min));
    println!("team {} | checkpoints {} | water {:.1} L/person | est. {:.0} kcal/person | readiness {:.0}/100 | recommendation: {}",
        r.team, r.checkpoints, r.water_l, r.kcal, r.readiness, r.recommendation);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1747 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print_report(&build(demo_input())); ExitCode::SUCCESS }
        Some("plan") => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1747 plan <file.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(path) {
                Ok(text) => { print_report(&build(parse_input(&text))); ExitCode::SUCCESS }
                Err(e) => { eprintln!("cannot read {}: {}", path, e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
                },
                None => { print!("{}", svg); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
        _ => { eprintln!("usage: ara1747 <demo|plan <file.json>|grafico [out.svg]|serve|--version>"); ExitCode::FAILURE }
    }
}
