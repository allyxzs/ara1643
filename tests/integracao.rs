
use ara1643::grafico::grafico_svg;
use ara1643::nucleo::{analyze, convert, demo_input, parse_conversions};
use ara1643::web::{i18n_keys, PAGE};
#[test] fn conversions_exact() {
    assert_eq!(convert(2.5, "km", "m").unwrap(), 2500.0);
    assert_eq!(convert(500.0, "mg", "g").unwrap(), 0.5);
    assert_eq!(convert(0.75, "kWh", "J").unwrap(), 2700000.0);
}
#[test] fn dimension_mismatch_rejected() {
    assert!(convert(3.0, "m", "kg").is_err());
    assert!(convert(1.0, "m", "furlong").is_err());
}
#[test] fn demo_score() {
    let r = analyze(&demo_input()).unwrap();
    assert_eq!(r.metrics[0].value, "5"); assert_eq!(r.metrics[1].value, "1");
    assert_eq!(r.score, 83);
}
#[test] fn parse_json_input() {
    let v = parse_conversions(r#"{"conversions":[{"value":1,"from":"h","to":"min"}]}"#);
    assert_eq!(v.len(), 1); assert_eq!(analyze(&v).unwrap().details[0], "1 h = 60 min  [time]");
}
#[test] fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg()); assert!(grafico_svg().starts_with("<svg"));
}
#[test] fn trilingual() {
    assert_eq!(i18n_keys("en"), i18n_keys("pt"));
    assert_eq!(i18n_keys("en"), i18n_keys("es"));
    for s in [r#"data-lang="en""#, r#"data-lang="pt""#, r#"data-lang="es""#, "localStorage", r#"lang="en""#] {
        assert!(PAGE.contains(s), "page missing {s}");
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for l in ["README.md", "README.pt-BR.md", "README.es.md"] { assert!(t.contains(l), "{f} -> {l}"); }
    }
}
