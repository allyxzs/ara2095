
//! Self-healing materials screening model (fixed coefficients, educational).
#[derive(Clone, Debug)]
pub struct Specimen { pub name: String, pub material: String, pub crack_mm: f64, pub dose_pct: f64, pub humidity_pct: f64, pub temp_c: f64, pub cycles: f64 }
#[derive(Clone, Debug)]
pub struct Result_ { pub name: String, pub score: f64, pub grade: String, pub efficiency: f64, pub healed_mm: f64, pub remaining_mm: f64, pub permeability_pct: f64, pub env_factor: f64, pub recommendations: Vec<String> }
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 { x.max(lo).min(hi) }
pub fn base_rate(material: &str) -> f64 { match material { "polymer" => 0.90, "concrete" => 0.82, "coating" => 0.76, "asphalt" => 0.68, _ => 0.70 } }
pub fn grade(score: f64) -> String { if score >= 75.0 { "A" } else if score >= 60.0 { "B" } else if score >= 45.0 { "C" } else if score >= 30.0 { "D" } else { "E" }.to_string() }
pub fn evaluate(s: &Specimen) -> Result_ {
    let crack = clamp(s.crack_mm, 0.01, 5.0);
    let crack_factor = 1.0 / (1.0 + crack * 0.55);
    let dose_factor = 0.55 + 0.45 * (1.0 - (-clamp(s.dose_pct, 0.0, 20.0) / 2.0).exp());
    let hum = 0.72 + 0.28 * (-((s.humidity_pct - 78.0) / 30.0).powi(2)).exp();
    let tmp = 0.78 + 0.22 * (-((s.temp_c - 22.0) / 14.0).powi(2)).exp();
    let env = hum * tmp;
    let cycle_factor = 1.0 / (1.0 + 0.07 * (clamp(s.cycles, 1.0, 50.0) - 1.0));
    let eff = clamp(base_rate(&s.material) * crack_factor * dose_factor * env * cycle_factor / 0.72, 0.0, 0.98);
    let score = (eff * 100.0 * 10.0).round() / 10.0;
    let mut recs = Vec::new();
    if crack > 0.8 { recs.push("wide".into()); }
    if s.humidity_pct < 55.0 { recs.push("dry".into()); }
    if (s.temp_c - 22.0).abs() > 12.0 { recs.push("hot".into()); }
    if s.cycles >= 5.0 { recs.push("cycles".into()); }
    if s.dose_pct < 1.5 { recs.push("dose".into()); }
    if recs.is_empty() { recs.push("good".into()); }
    Result_ { name: s.name.clone(), score, grade: grade(score), efficiency: eff, healed_mm: crack * eff, remaining_mm: crack * (1.0 - eff), permeability_pct: eff.powf(1.3) * 100.0, env_factor: env, recommendations: recs }
}
pub fn demo() -> Vec<Specimen> { vec![
    Specimen{name:"Bridge deck panel".into(),material:"concrete".into(),crack_mm:0.3,dose_pct:3.0,humidity_pct:78.0,temp_c:22.0,cycles:1.0},
    Specimen{name:"Polymer membrane".into(),material:"polymer".into(),crack_mm:0.15,dose_pct:4.0,humidity_pct:70.0,temp_c:24.0,cycles:2.0},
    Specimen{name:"Facade coating".into(),material:"coating".into(),crack_mm:0.6,dose_pct:1.2,humidity_pct:45.0,temp_c:31.0,cycles:3.0},
    Specimen{name:"Asphalt patch".into(),material:"asphalt".into(),crack_mm:1.2,dose_pct:2.0,humidity_pct:60.0,temp_c:18.0,cycles:6.0},
] }
pub fn result_json(r: &Result_) -> String {
    let recs: Vec<String> = r.recommendations.iter().map(|x| format!("\"{}\"", x)).collect();
    format!("{{\"name\":\"{}\",\"score\":{:.1},\"grade\":\"{}\",\"metrics\":[{{\"k\":\"efficiency\",\"v\":\"{:.1}\"}},{{\"k\":\"healed\",\"v\":\"{:.3}\"}},{{\"k\":\"remaining\",\"v\":\"{:.3}\"}},{{\"k\":\"permeability\",\"v\":\"{:.1}\"}},{{\"k\":\"env\",\"v\":\"{:.2}\"}}],\"recommendations\":[{}]}}",
        r.name.replace('"', "'"), r.score, r.grade, r.efficiency * 100.0, r.healed_mm, r.remaining_mm, r.permeability_pct, r.env_factor, recs.join(","))
}
pub fn demo_json() -> String {
    let items: Vec<String> = demo().iter().map(|s| result_json(&evaluate(s))).collect();
    format!("{{\"agente\":\"ara2095\",\"referenceDate\":\"2026-12-18\",\"items\":[{}]}}", items.join(","))
}
