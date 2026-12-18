//! Core scoring for ARA 2051 — Digital Twin Builder.
pub const AGENTE: &str = "ara2051";
pub const PORTA: u16 = 20510;
pub const VERSAO: &str = "1.0.0";
pub const ACCENT: &str = "#fb923c";
pub const FIELD_A: &str = "drift_pct";
pub const FIELD_B: &str = "sensor_coverage_pct";
pub const FIELD_C: &str = "latency_ms";

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub a: f64,
    pub b: f64,
    pub c: f64,
}

#[derive(Clone, Debug)]
pub struct Scored {
    pub name: String,
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub score: f64,
    pub band: &'static str,
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub items: Vec<Scored>,
    pub average: f64,
    pub top: String,
}

pub fn demo_items() -> Vec<Item> {
    vec![
        Item { name: "Water pump".into(), a: 4.0, b: 92.0, c: 120.0 },
        Item { name: "Greenhouse bay".into(), a: 7.0, b: 85.0, c: 200.0 },
        Item { name: "Server rack".into(), a: 2.0, b: 98.0, c: 40.0 },
        Item { name: "Elevator car".into(), a: 9.0, b: 78.0, c: 260.0 },
        Item { name: "Cold room".into(), a: 5.0, b: 88.0, c: 150.0 },
        Item { name: "Hydraulic press".into(), a: 13.0, b: 64.0, c: 340.0 },
    ]
}

pub fn band(score: f64) -> &'static str {
    if score >= 75.0 {
        "high"
    } else if score >= 55.0 {
        "moderate"
    } else if score >= 35.0 {
        "watch"
    } else {
        "low"
    }
}

fn norm(v: f64, cap: f64, invert: bool) -> f64 {
    let x = (v / cap).clamp(0.0, 1.0);
    if invert { 1.0 - x } else { x }
}

pub fn score_item(it: &Item) -> f64 {
    let total = 0.4 * norm(it.a, 20.0, true)
        + 0.35 * norm(it.b, 100.0, false)
        + 0.25 * norm(it.c, 500.0, true);
    ((total * 100.0 + 1e-9) * 10.0).round() / 10.0
}

pub fn analyze(items: &[Item]) -> Result<Summary, String> {
    if items.is_empty() {
        return Err("items must be a non-empty list".into());
    }
    let mut out: Vec<Scored> = Vec::new();
    let mut sum = 0.0;
    for it in items {
        if it.name.trim().is_empty() {
            return Err("each item needs a name".into());
        }
        let s = score_item(it);
        sum += s;
        out.push(Scored { name: it.name.clone(), a: it.a, b: it.b, c: it.c, score: s, band: band(s) });
    }
    out.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap().then(x.name.cmp(&y.name)));
    let average = ((sum / out.len() as f64 + 1e-9) * 10.0).round() / 10.0;
    let top = out[0].name.clone();
    Ok(Summary { items: out, average, top })
}

pub fn demo() -> Summary {
    analyze(&demo_items()).expect("demo items are valid")
}

pub fn report(s: &Summary, lang: &str) -> String {
    let title = match lang {
        "pt" => "ARA 2051 — Construtor de Gêmeo Digital",
        "es" => "ARA 2051 — Constructor de Gemelo Digital",
        _ => "ARA 2051 — Digital Twin Builder",
    };
    let mut out = format!("{} (demo, 2026-12-18)", title);
    for r in &s.items {
        out.push_str(&format!("\n- {:<22} {:5.1}  {}", r.name, r.score, r.band));
    }
    out.push_str(&format!("\naverage {:.1} · top {} · {} items", s.average, s.top, s.items.len()));
    out
}
