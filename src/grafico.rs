
use crate::nucleo::{analyze, demo_input};
pub fn grafico_svg() -> String {
    let r = analyze(&demo_input()).unwrap();
    let vals: Vec<f64> = r.metrics.iter().map(|m| m.value.parse::<f64>().unwrap_or(0.0).abs()).collect();
    let max = vals.iter().cloned().fold(1.0f64, f64::max);
    let h = 110 + r.metrics.len()*56;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{h}\" viewBox=\"0 0 760 {h}\"><rect width=\"100%\" height=\"100%\" fill=\"#070b12\"/><text x=\"24\" y=\"40\" fill=\"#eef4ff\" font-size=\"22\" font-weight=\"bold\">Measurement and Units Lab — score {}</text>\n", r.score);
    for (i, m) in r.metrics.iter().enumerate() {
        let w = vals[i]/max*420.0; let y = 70 + i*56;
        s += &format!("<text x=\"24\" y=\"{}\" fill=\"#cbd5e1\" font-size=\"14\">{}</text><rect x=\"210\" y=\"{y}\" width=\"{w:.2}\" height=\"26\" rx=\"8\" fill=\"#38bdf8\"/><text x=\"{:.2}\" y=\"{}\" fill=\"#eef4ff\" font-size=\"14\">{}</text>\n", y+18, m.key, 222.0+w, y+18, m.value);
    }
    s += "</svg>\n"; s
}
