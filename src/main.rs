
use ara2095::json::{get_num, get_str, objects};
use ara2095::nucleo::{demo_json, evaluate, result_json, Specimen};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with("--lang")).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => println!("ara2095 1.0.0"),
        Some("demo") | None => println!("{}", demo_json()),
        Some("grafico") => {
            let svg = ara2095::grafico::svg();
            if let Some(p) = args.get(1) { std::fs::write(p, svg).expect("write grafico"); } else { print!("{}", svg); }
        }
        Some("evaluate") => {
            let path = args.get(1).expect("usage: ara2095 evaluate exemplo/especimes.json");
            let text = std::fs::read_to_string(path).expect("read example");
            let items: Vec<String> = objects(&text).iter().map(|o| {
                let s = Specimen { name: get_str(o, "name").unwrap_or_else(|| "Specimen".into()),
                    material: get_str(o, "material").unwrap_or_else(|| "concrete".into()),
                    crack_mm: get_num(o, "crackMm", 0.3), dose_pct: get_num(o, "dosePct", 3.0),
                    humidity_pct: get_num(o, "humidityPct", 78.0), temp_c: get_num(o, "tempC", 22.0),
                    cycles: get_num(o, "cycles", 1.0) };
                result_json(&evaluate(&s))
            }).collect();
            println!("{{\"items\":[{}]}}", items.join(","));
        }
        Some("serve") => ara2095::web::serve().expect("serve"),
        Some(other) => { eprintln!("unknown command: {} (demo|evaluate|grafico|serve|--version)", other); std::process::exit(2); }
    }
}
