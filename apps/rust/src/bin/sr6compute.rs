//! Command-line front end to the rules engine, for tests: sr6compute [--data sr6data.json] characters.json [--helpers]
//! prints compute() (or the career helper results) for each character as JSON.
use sr6::rules;
use sr6::value::V;
use sr6::{d, l};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut data_path = "../../shared/sr6data.json".to_string();
    if args.len() >= 2 && args[0] == "--data" { data_path = args[1].clone(); args.drain(..2); }
    rules::load_data_text(&std::fs::read_to_string(&data_path).expect("can't read sr6data.json")).expect("bad data");
    let input = V::parse(&std::fs::read_to_string(&args[0]).expect("can't read input")).expect("bad JSON");
    let chars = if input.is_list() { input.l().to_vec() } else { vec![input.clone()] };
    let mode = args.get(1).cloned().unwrap_or_default();
    let mut out = vec![];
    for ch0 in &chars {
        let r = rules::compute(ch0);
        if mode == "--sheet" {          // the character sheet HTML and the Roll20 export, for the parity test
            let c = rules::normalize(ch0.clone());
            out.push(d! {"html" => sr6::sheet::html_sheet(&c, &r, "X"), "roll20" => sr6::roll20::export(&c, &r)});
            continue;
        }
        if mode != "--helpers" { out.push(r); continue; }
        let ch = rules::normalize(ch0.clone());
        let t3 = |t: (V, V, String)| l![t.0, t.1, t.2];
        let mut raise = V::dict();
        for a in &rules::data().all_attrs { raise.set(&format!("Attribute|{a}"), t3(rules::career_raise(&ch, &r, "Attribute", a))); }
        for s in rules::data().skills.l() {
            let nm = s["name"].s();
            raise.set(&format!("Active skill|{nm}"), t3(rules::career_raise(&ch, &r, "Active skill", nm)));
            let (st, tip) = rules::career_spec_options(&r, nm);
            raise.set(&format!("spec|{nm}"), l![st.map(V::from).unwrap_or(V::None), tip]);
        }
        let mut ql = vec![];
        for k in ["positive", "negative"] { for i in 0..ch[k].len() { ql.push(t3(rules::career_quality_limits(&ch, &r, k, i))); } }
        let gl: Vec<V> = (0..ch["gear"].len()).map(|i| rules::career_gear_limits(&ch, &r, i)).collect();
        let (b, lo) = rules::finish_check(&r, 0);
        let (lo_, hi_) = rules::conversion_range(&ch, &r);
        let oc: Vec<V> = (lo_..=hi_.min(lo_ + 12)).map(|c| { let o = rules::conversion_outcome(&r, c); l![o.0, o.1, o.2, o.3] }).collect();
        out.push(d! {"raise" => raise, "quality" => V::List(ql),
            "grade" => l![t3(rules::career_grade_limits(&ch, &r, "transhuman")), t3(rules::career_grade_limits(&ch, &r, "initiation"))],
            "gear" => V::List(gl), "finish" => l![V::List(b.into_iter().map(|(t, s)| l![t, s]).collect()), V::List(lo.into_iter().map(V::from).collect())],
            "conv_range" => l![lo_, hi_], "best" => rules::best_conversion(&ch, &r), "outcomes" => V::List(oc)});
    }
    let res = if input.is_list() { V::List(out) } else { out.into_iter().next().unwrap_or(V::None) };
    println!("{}", res.to_json(None));
}
