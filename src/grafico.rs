
use crate::nucleo::{demo, evaluate};
pub fn svg() -> String {
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"900\" height=\"460\" viewBox=\"0 0 900 460\"><rect width=\"900\" height=\"460\" fill=\"#0b1220\"/><text x=\"40\" y=\"52\" fill=\"#e8f2fb\" font-family=\"sans-serif\" font-size=\"28\" font-weight=\"bold\">ARA 2095 · Healing efficiency by specimen</text>");
    for (i, sp) in demo().iter().enumerate() {
        let r = evaluate(sp); let y = 100 + i * 84; let w = (r.score * 5.6) as i64;
        s += &format!("<text x=\"40\" y=\"{}\" fill=\"#a9c2d8\" font-family=\"sans-serif\" font-size=\"19\">{}</text><rect x=\"40\" y=\"{}\" width=\"560\" height=\"26\" rx=\"13\" fill=\"#ffffff22\"/><rect x=\"40\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"13\" fill=\"#34d399\"/><text x=\"620\" y=\"{}\" fill=\"#34d399\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\">{:.1} ({})</text>", y, sp.name, y + 10, y + 10, w, y + 32, r.score, r.grade);
    }
    s += "<text x=\"40\" y=\"440\" fill=\"#7d97ad\" font-family=\"sans-serif\" font-size=\"15\">Deterministic demo · reference 2026-12-18 · local model, not certification</text></svg>\n";
    s
}
