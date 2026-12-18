
// SI units, prefixes and dimensional analysis (std only, no crates).
#[derive(Debug, Clone)]
pub struct Metric { pub key: String, pub value: String }
#[derive(Debug, Clone)]
pub struct Result_ { pub score: i64, pub verdict_key: String, pub metrics: Vec<Metric>, pub details: Vec<String> }
#[derive(Debug, Clone)]
pub struct Conversion { pub value: f64, pub from: String, pub to: String }
pub fn unit(symbol: &str) -> Option<(&'static str, f64, i64)> {
    Some(match symbol {
        "mm" => ("length", 0.001, 1), "cm" => ("length", 0.01, 1), "m" => ("length", 1.0, 0),
        "km" => ("length", 1000.0, 1), "in" => ("length", 0.0254, 0), "ft" => ("length", 0.3048, 0),
        "mg" => ("mass", 0.000001, 1), "g" => ("mass", 0.001, 0), "kg" => ("mass", 1.0, 0), "t" => ("mass", 1000.0, 0),
        "ms" => ("time", 0.001, 1), "s" => ("time", 1.0, 0), "min" => ("time", 60.0, 0), "h" => ("time", 3600.0, 0),
        "mL" => ("volume", 0.001, 1), "L" => ("volume", 1.0, 0), "m3" => ("volume", 1000.0, 0),
        "J" => ("energy", 1.0, 0), "kJ" => ("energy", 1000.0, 1), "Wh" => ("energy", 3600.0, 0), "kWh" => ("energy", 3600000.0, 1),
        "Pa" => ("pressure", 1.0, 0), "kPa" => ("pressure", 1000.0, 1), "bar" => ("pressure", 100000.0, 0),
        _ => return None,
    })
}
pub fn convert(value: f64, from: &str, to: &str) -> std::result::Result<f64, String> {
    let (df, ff, _) = unit(from).ok_or_else(|| format!("unknown unit {from}"))?;
    let (dt, ft, _) = unit(to).ok_or_else(|| format!("unknown unit {to}"))?;
    if df != dt { return Err(format!("dimension mismatch: {from} is {df}, {to} is {dt}")); }
    Ok(value * ff / ft)
}
pub fn demo_input() -> Vec<Conversion> {
    vec![(2.5,"km","m"),(500.0,"mg","g"),(90.0,"min","s"),(1.2,"L","mL"),(3.0,"m","kg"),(0.75,"kWh","J")]
        .into_iter().map(|(value,from,to)| Conversion{value,from:from.into(),to:to.into()}).collect()
}
pub fn analyze(convs: &[Conversion]) -> std::result::Result<Result_, String> {
    if convs.is_empty() { return Err("conversions must be a non-empty array".into()); }
    let (mut ok, mut rejected, mut prefix_steps) = (0i64, 0i64, 0i64);
    let mut dims: Vec<&str> = Vec::new(); let mut details = Vec::new();
    for c in convs {
        match convert(c.value, &c.from, &c.to) {
            Ok(v) => { ok += 1;
                let (dim, _, pf) = unit(&c.from).unwrap(); let (_, _, pt) = unit(&c.to).unwrap();
                prefix_steps += pf + pt; if !dims.contains(&dim) { dims.push(dim); }
                details.push(format!("{} {} = {} {}  [{dim}]", trim(c.value), c.from, trim(v), c.to)); }
            Err(e) => { rejected += 1; details.push(format!("REJECTED {} {} -> {}: {e}", trim(c.value), c.from, c.to)); }
        }
    }
    let score = (100.0 * ok as f64 / convs.len() as f64).round() as i64;
    Ok(Result_ { score, verdict_key: if score>=85 {"strong".into()} else if score>=55 {"ok".into()} else {"weak".into()},
        metrics: vec![Metric{key:"converted".into(),value:ok.to_string()},
                      Metric{key:"rejected".into(),value:rejected.to_string()},
                      Metric{key:"dimensions".into(),value:dims.len().to_string()},
                      Metric{key:"prefixSteps".into(),value:prefix_steps.to_string()}],
        details })
}
pub fn trim(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 { format!("{}", v as i64) }
    else { let s = format!("{v:.6}"); s.trim_end_matches('0').trim_end_matches('.').to_string() }
}
pub fn parse_conversions(json: &str) -> Vec<Conversion> {
    let mut out = Vec::new(); let mut rest = json;
    while let Some(i) = rest.find("\"value\"") {
        rest = &rest[i+7..];
        let num: String = rest.chars().skip_while(|c| *c==':'||c.is_whitespace())
            .take_while(|c| c.is_ascii_digit()||matches!(c,'.'|'-'|'+'|'e'|'E')).collect();
        let grab = |s: &str, key: &str| -> String {
            if let Some(j) = s.find(key) { let s2 = &s[j+key.len()..];
                if let Some(q1) = s2.find('"') { if let Some(q2) = s2[q1+1..].find('"') {
                    return s2[q1+1..q1+1+q2].to_string(); } } }
            String::new() };
        let from = grab(rest, "\"from\""); let to = grab(rest, "\"to\"");
        if let Ok(value) = num.parse::<f64>() {
            if !from.is_empty() && !to.is_empty() { out.push(Conversion{value,from,to}); }
        }
        if let Some(j) = rest.find("\"to\"") { rest = &rest[j+4..]; } else { break; }
    }
    out
}
pub fn result_json(r: &Result_) -> String {
    let esc = |s:&str| s.replace('\\',"\\\\").replace('"',"\\\"");
    let metrics: Vec<String> = r.metrics.iter().map(|m| format!("{{\"key\":\"{}\",\"value\":\"{}\"}}", esc(&m.key), esc(&m.value))).collect();
    let details: Vec<String> = r.details.iter().map(|d| format!("\"{}\"", esc(d))).collect();
    format!("{{\"agent\":\"ara1643\",\"score\":{},\"verdictKey\":\"{}\",\"metrics\":[{}],\"details\":[{}]}}",
            r.score, r.verdict_key, metrics.join(","), details.join(","))
}
pub fn demo_json() -> String {
    let input = r#"{"conversions":[{"value":2.5,"from":"km","to":"m"},{"value":500,"from":"mg","to":"g"},{"value":90,"from":"min","to":"s"},{"value":1.2,"from":"L","to":"mL"},{"value":3,"from":"m","to":"kg"},{"value":0.75,"from":"kWh","to":"J"}]}"#;
    format!("{{\"input\":{input},\"result\":{}}}", result_json(&analyze(&demo_input()).unwrap()))
}
