//! Career mode: undo the last purchase (nuyen) or Karma spend, back to the last pay day (user's choice, Nov 2026).
//!
//! Every accepted career change that spends nuyen or Karma is kept in `ch["career"]["purchases"]` with a patch of what it
//! changed: a field's before / after value, or a row it added (`ins`). Undoing applies the patch backwards to the current
//! character, so later unrelated edits stay; it refuses when something it changed has been changed again. A pay day (more
//! nuyen income, more Karma earned) drops the entries of that kind: they can no longer be undone this way.
use crate::d;
use crate::value::V;

/// what changed from `b` to `a`: None if nothing
pub fn diff(b: &V, a: &V) -> Option<V> {
    if b == a { return None; }
    if b.is_dict() && a.is_dict() {
        let mut k = V::dict();
        let mut keys = a.keys();
        for x in b.keys() { if !keys.contains(&x) { keys.push(x); } }
        for key in keys {
            let (bv, av) = (if b.has(&key) { b.get(&key).clone() } else { V::None }, if a.has(&key) { a.get(&key).clone() } else { V::None });
            if let Some(p) = diff(&bv, &av) { k.set(&key, p); }
        }
        return Some(d! {"t" => "dict", "k" => k});
    }
    if b.is_list() && a.is_list() {
        let (bl, al) = (b.l(), a.l());
        if al.len() == bl.len() + 1 {          // one row added (a purchase, a Karma log row ...)
            let p = (0..al.len()).find(|&i| i >= bl.len() || al[i] != bl[i]).unwrap();
            let mut rest = al.to_vec();
            rest.remove(p);
            if rest == bl { return Some(d! {"t" => "ins", "at" => p as i64, "item" => al[p].clone()}); }
        }
        if al.len() == bl.len() {
            let mut i = V::dict();
            for (n, (x, y)) in bl.iter().zip(al.iter()).enumerate() { if let Some(p) = diff(x, y) { i.set(&n.to_string(), p); } }
            return Some(d! {"t" => "list", "i" => i});
        }
    }
    Some(d! {"t" => "set", "b" => b.clone(), "a" => a.clone()})
}

/// the same row (a row added by the purchase may have been edited since, e.g. a label): same name, or equal
fn same_row(x: &V, item: &V) -> bool {
    x == item || (x.is_dict() && item.is_dict() && item["name"].is_str() && x["name"] == item["name"])
}

/// `cur` with the patch undone, or why it can't be
pub fn revert(cur: &V, p: &V) -> Result<V, String> {
    match p["t"].s() {
        "set" => {
            if *cur == p["a"] { Ok(p["b"].clone()) } else if *cur == p["b"] { Ok(cur.clone()) } else { Err("it has been changed since".into()) }
        }
        "dict" => {
            let mut c = if cur.is_dict() { cur.clone() } else { V::dict() };
            for (k, pp) in p["k"].d().unwrap() {
                let v = if c.has(k) { c.get(k).clone() } else { V::None };
                let nv = revert(&v, pp)?;
                if nv.is_none() { if c.has(k) { c.remove_key(k); } } else { c.set(k, nv); }
            }
            Ok(c)
        }
        "list" => {
            let mut c = cur.clone();
            if !c.is_list() { return Err("it has been changed since".into()); }
            for (k, pp) in p["i"].d().unwrap() {
                let i: usize = k.parse().unwrap_or(usize::MAX);
                if i >= c.len() { return Err("it has been changed since".into()); }
                let nv = revert(&c.l()[i], pp)?;
                c.lm()[i] = nv;
            }
            Ok(c)
        }
        "ins" => {
            let mut c = cur.clone();
            if !c.is_list() { return Err("it has been changed since".into()); }
            let at = p["at"].int() as usize;
            let item = &p["item"];
            let j = if at < c.len() && same_row(&c.l()[at], item) { Some(at) } else { c.l().iter().position(|x| same_row(x, item)) };
            match j { Some(j) => { c.lm().remove(j); Ok(c) } None => Err("it has already been removed".into()) }
        }
        _ => Ok(cur.clone()),
    }
}

/// a short description of a change, for the button's hover text and the message
pub fn describe(after: &V, p: &V) -> String {
    let mut out: Vec<String> = vec![];
    let k = &p["k"];
    let rows = |key: &str, verb_new: &str, verb_more: &str, out: &mut Vec<String>| {
        let q = &k[key];
        if q["t"].s() == "ins" { out.push(format!("{verb_new} {}", q["item"]["name"].py())); }
        if q["t"].s() == "list" { for i in q["i"].keys() { out.push(format!("{verb_more} {}", after[key][i.parse::<usize>().unwrap_or(0)]["name"].py())); } }
    };
    rows("gear", "Bought", "More of", &mut out);
    rows("positive", "Quality", "Quality level", &mut out);
    rows("negative", "Quality", "Quality level", &mut out);
    let kl = &k["career"]["k"]["karma_log"];
    if kl["t"].s() == "ins" {
        let it = &kl["item"];
        let what = [it["type"].py(), it["what"].py(), it["detail"].py()].into_iter().filter(|s| !s.is_empty() && s != "None").collect::<Vec<_>>().join(" ");
        if !what.is_empty() { out.push(what); }
    }
    if out.is_empty() { "a change".into() } else { out.join(", ") }
}

/// the character without its undo list (what a patch covers)
pub fn strip(ch: &V) -> V {
    let mut c = ch.clone();
    if c["career"].is_dict() && c["career"].has("purchases") { c["career"].remove_key("purchases"); }
    c
}
