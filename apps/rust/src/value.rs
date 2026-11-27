//! A dynamic value with Python semantics (None, bool, int, float, str, list, dict), so the rules engine can be a close
//! port of apps/python-qt/sr6/rules.py (via apps/cpp-qt/src/rules.cpp) and give exactly the same results: ints and floats
//! stay distinct, dicts keep insertion order, round() / str() of floats / sum() behave as in Python 3.12+.
use indexmap::IndexMap;
use std::cmp::Ordering;
use std::ops::{Add, Div, Index, IndexMut, Mul, Neg, Sub};

#[derive(Clone, Debug, Default)]
pub enum V {
    #[default]
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<V>),
    Dict(IndexMap<String, V>),
}

pub static NONE: V = V::None;

#[macro_export]
macro_rules! d {
    () => { $crate::value::V::Dict(indexmap::IndexMap::new()) };
    ($($k:expr => $v:expr),+ $(,)?) => {{
        let mut m = indexmap::IndexMap::new();
        $( m.insert(String::from($k), $crate::value::V::from($v)); )+
        $crate::value::V::Dict(m)
    }};
}
#[macro_export]
macro_rules! l {
    () => { $crate::value::V::List(Vec::new()) };
    ($($v:expr),+ $(,)?) => { $crate::value::V::List(vec![$( $crate::value::V::from($v) ),+]) };
}

impl From<bool> for V { fn from(b: bool) -> V { V::Bool(b) } }
impl From<i64> for V { fn from(x: i64) -> V { V::Int(x) } }
impl From<i32> for V { fn from(x: i32) -> V { V::Int(x as i64) } }
impl From<usize> for V { fn from(x: usize) -> V { V::Int(x as i64) } }
impl From<f64> for V { fn from(x: f64) -> V { V::Float(x) } }
impl From<&str> for V { fn from(s: &str) -> V { V::Str(s.to_string()) } }
impl From<String> for V { fn from(s: String) -> V { V::Str(s) } }
impl From<&String> for V { fn from(s: &String) -> V { V::Str(s.clone()) } }
impl From<&V> for V { fn from(v: &V) -> V { v.clone() } }
impl From<Vec<V>> for V { fn from(v: Vec<V>) -> V { V::List(v) } }
impl From<Option<V>> for V { fn from(v: Option<V>) -> V { v.unwrap_or(V::None) } }

impl V {
    pub fn dict() -> V { V::Dict(IndexMap::new()) }
    pub fn list() -> V { V::List(Vec::new()) }
    pub fn is_none(&self) -> bool { matches!(self, V::None) }
    pub fn is_num(&self) -> bool { matches!(self, V::Int(_) | V::Float(_) | V::Bool(_)) }
    pub fn is_int(&self) -> bool { matches!(self, V::Int(_) | V::Bool(_)) }
    pub fn is_float(&self) -> bool { matches!(self, V::Float(_)) }
    pub fn is_str(&self) -> bool { matches!(self, V::Str(_)) }
    pub fn is_list(&self) -> bool { matches!(self, V::List(_)) }
    pub fn is_dict(&self) -> bool { matches!(self, V::Dict(_)) }
    /// "in (None, '')"
    pub fn blank(&self) -> bool { matches!(self, V::None) || matches!(self, V::Str(s) if s.is_empty()) }
    pub fn num(&self) -> f64 {
        match self { V::Int(i) => *i as f64, V::Float(f) => *f, V::Bool(b) => *b as i64 as f64, _ => 0.0 }
    }
    pub fn int(&self) -> i64 {
        match self { V::Int(i) => *i, V::Float(f) => *f as i64, V::Bool(b) => *b as i64, _ => 0 }
    }
    pub fn truthy(&self) -> bool {
        match self {
            V::None => false, V::Bool(b) => *b, V::Int(i) => *i != 0, V::Float(f) => *f != 0.0,
            V::Str(s) => !s.is_empty(), V::List(l) => !l.is_empty(), V::Dict(d) => !d.is_empty(),
        }
    }
    /// the string, or "" for anything else
    pub fn s(&self) -> &str { match self { V::Str(s) => s, _ => "" } }
    /// Python str()
    pub fn py(&self) -> String {
        match self {
            V::None => "None".into(), V::Bool(b) => if *b { "True".into() } else { "False".into() },
            V::Int(i) => i.to_string(), V::Float(f) => pyrepr(*f), V::Str(s) => s.clone(), _ => self.to_json(None),
        }
    }
    pub fn l(&self) -> &[V] { match self { V::List(l) => l, _ => &[] } }
    pub fn lm(&mut self) -> &mut Vec<V> { if let V::List(l) = self { l } else { panic!("not a list") } }
    pub fn d(&self) -> Option<&IndexMap<String, V>> { match self { V::Dict(d) => Some(d), _ => None } }
    pub fn dm(&mut self) -> &mut IndexMap<String, V> { if let V::Dict(d) = self { d } else { panic!("not a dict") } }
    pub fn len(&self) -> usize { match self { V::List(l) => l.len(), V::Dict(d) => d.len(), V::Str(s) => s.chars().count(), _ => 0 } }
    pub fn has(&self, k: &str) -> bool { matches!(self, V::Dict(d) if d.contains_key(k)) }
    pub fn get(&self, k: &str) -> &V { match self { V::Dict(d) => d.get(k).unwrap_or(&NONE), _ => &NONE } }
    pub fn get_or(&self, k: &str, dflt: V) -> V { match self { V::Dict(d) => d.get(k).cloned().unwrap_or(dflt), _ => dflt } }
    pub fn set(&mut self, k: &str, v: impl Into<V>) { self.dm().insert(k.to_string(), v.into()); }
    pub fn push(&mut self, v: impl Into<V>) { self.lm().push(v.into()); }
    pub fn update(&mut self, o: &V) { if let Some(od) = o.d() { for (k, v) in od { self.dm().insert(k.clone(), v.clone()); } } }
    pub fn keys(&self) -> Vec<String> { self.d().map(|d| d.keys().cloned().collect()).unwrap_or_default() }
    pub fn at(&self, i: usize) -> &V { self.l().get(i).unwrap_or(&NONE) }
    pub fn last(&self) -> &V { self.l().last().unwrap_or(&NONE) }
    pub fn remove_key(&mut self, k: &str) -> V { if let V::Dict(d) = self { d.shift_remove(k).unwrap_or(V::None) } else { V::None } }

    // ---------------- JSON ----------------
    pub fn from_json(v: &serde_json::Value) -> V {
        use serde_json::Value as J;
        match v {
            J::Null => V::None,
            J::Bool(b) => V::Bool(*b),
            J::Number(n) => if let Some(i) = n.as_i64() { V::Int(i) } else if let Some(u) = n.as_u64() { V::Int(u as i64) } else { V::Float(n.as_f64().unwrap_or(0.0)) },
            J::String(s) => V::Str(s.clone()),
            J::Array(a) => V::List(a.iter().map(V::from_json).collect()),
            J::Object(o) => V::Dict(o.iter().map(|(k, v)| (k.clone(), V::from_json(v))).collect()),
        }
    }
    pub fn parse(text: &str) -> Result<V, String> {
        serde_json::from_str::<serde_json::Value>(text).map(|j| V::from_json(&j)).map_err(|e| e.to_string())
    }
    /// JSON like Python's json.dumps: compact uses ", " and ": "; indent uses "," and newlines
    pub fn to_json(&self, indent: Option<usize>) -> String { let mut o = String::new(); self.json_into(&mut o, indent, 0); o }
    fn json_into(&self, o: &mut String, indent: Option<usize>, level: usize) {
        let nl = |o: &mut String, lv: usize| { if let Some(n) = indent { o.push('\n'); o.push_str(&" ".repeat(n * lv)); } };
        match self {
            V::None => o.push_str("null"),
            V::Bool(b) => o.push_str(if *b { "true" } else { "false" }),
            V::Int(i) => o.push_str(&i.to_string()),
            V::Float(f) => o.push_str(&if f.is_nan() { "NaN".into() } else if f.is_infinite() { if *f > 0.0 { "Infinity".into() } else { "-Infinity".into() } } else { pyrepr(*f) }),
            V::Str(s) => o.push_str(&serde_json::to_string(s).unwrap()),
            V::List(l) => {
                if l.is_empty() { o.push_str("[]"); return; }
                o.push('[');
                for (k, x) in l.iter().enumerate() {
                    if k > 0 { o.push_str(if indent.is_some() { "," } else { ", " }); }
                    nl(o, level + 1);
                    x.json_into(o, indent, level + 1);
                }
                nl(o, level);
                o.push(']');
            }
            V::Dict(d) => {
                if d.is_empty() { o.push_str("{}"); return; }
                o.push('{');
                for (k, (key, x)) in d.iter().enumerate() {
                    if k > 0 { o.push_str(if indent.is_some() { "," } else { ", " }); }
                    nl(o, level + 1);
                    o.push_str(&serde_json::to_string(key).unwrap());
                    o.push_str(": ");
                    x.json_into(o, indent, level + 1);
                }
                nl(o, level);
                o.push('}');
            }
        }
    }
}

impl Index<&str> for V { type Output = V; fn index(&self, k: &str) -> &V { self.get(k) } }
impl IndexMut<&str> for V {
    fn index_mut(&mut self, k: &str) -> &mut V { self.dm().entry(k.to_string()).or_insert(V::None) }
}
impl Index<usize> for V { type Output = V; fn index(&self, i: usize) -> &V { self.at(i) } }
impl IndexMut<usize> for V { fn index_mut(&mut self, i: usize) -> &mut V { &mut self.lm()[i] } }

// Python ==: numbers by value, bool counts as int
impl PartialEq for V {
    fn eq(&self, o: &V) -> bool {
        match (self, o) {
            (a, b) if a.is_num() && b.is_num() => if a.is_int() && b.is_int() { a.int() == b.int() } else { a.num() == b.num() },
            (V::None, V::None) => true,
            (V::Str(a), V::Str(b)) => a == b,
            (V::List(a), V::List(b)) => a == b,
            (V::Dict(a), V::Dict(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k) == Some(v)),
            _ => false,
        }
    }
}
impl PartialOrd for V {
    fn partial_cmp(&self, o: &V) -> Option<Ordering> {
        match (self, o) {
            (V::Str(a), V::Str(b)) => a.partial_cmp(b),
            (a, b) if a.is_int() && b.is_int() => a.int().partial_cmp(&b.int()),
            (a, b) => a.num().partial_cmp(&b.num()),
        }
    }
}
impl PartialEq<i64> for V { fn eq(&self, o: &i64) -> bool { *self == V::Int(*o) } }
impl PartialOrd<i64> for V { fn partial_cmp(&self, o: &i64) -> Option<Ordering> { self.partial_cmp(&V::Int(*o)) } }

fn numres(a: &V, b: &V, i: Option<i64>, f: f64) -> V { if a.is_int() && b.is_int() { V::Int(i.unwrap_or(0)) } else { V::Float(f) } }
impl Add for &V {
    type Output = V;
    fn add(self, b: &V) -> V {
        match (self, b) {
            (V::Str(x), V::Str(y)) => V::Str(format!("{x}{y}")),
            (V::List(x), V::List(y)) => V::List(x.iter().chain(y.iter()).cloned().collect()),
            _ => numres(self, b, self.int().checked_add(b.int()), self.num() + b.num()),
        }
    }
}
impl Sub for &V { type Output = V; fn sub(self, b: &V) -> V { numres(self, b, self.int().checked_sub(b.int()), self.num() - b.num()) } }
impl Mul for &V { type Output = V; fn mul(self, b: &V) -> V { numres(self, b, self.int().checked_mul(b.int()), self.num() * b.num()) } }
impl Div for &V { type Output = V; fn div(self, b: &V) -> V { V::Float(self.num() / b.num()) } }
impl Neg for &V { type Output = V; fn neg(self) -> V { if self.is_int() { V::Int(-self.int()) } else { V::Float(-self.num()) } } }
macro_rules! owned_ops {
    ($($tr:ident $f:ident),*) => {$(
        impl $tr for V { type Output = V; fn $f(self, b: V) -> V { (&self).$f(&b) } }
        impl $tr<&V> for V { type Output = V; fn $f(self, b: &V) -> V { (&self).$f(b) } }
        impl $tr<V> for &V { type Output = V; fn $f(self, b: V) -> V { self.$f(&b) } }
        impl $tr<i64> for V { type Output = V; fn $f(self, b: i64) -> V { (&self).$f(&V::Int(b)) } }
        impl $tr<i64> for &V { type Output = V; fn $f(self, b: i64) -> V { self.$f(&V::Int(b)) } }
        impl $tr<f64> for V { type Output = V; fn $f(self, b: f64) -> V { (&self).$f(&V::Float(b)) } }
        impl $tr<f64> for &V { type Output = V; fn $f(self, b: f64) -> V { self.$f(&V::Float(b)) } }
    )*};
}
owned_ops!(Add add, Sub sub, Mul mul, Div div);
impl Neg for V { type Output = V; fn neg(self) -> V { -&self } }

pub fn floordiv(a: &V, b: &V) -> V {
    if a.is_int() && b.is_int() {
        let (x, y) = (a.int(), b.int());
        let q = x / y;
        V::Int(if x % y != 0 && ((x < 0) != (y < 0)) { q - 1 } else { q })
    }
    else { V::Float((a.num() / b.num()).floor()) }
}
/// Python max(a, b): the first of the maximal
pub fn vmax(a: &V, b: &V) -> V { if b > a { b.clone() } else { a.clone() } }
pub fn vmin(a: &V, b: &V) -> V { if b < a { b.clone() } else { a.clone() } }
/// Python round(x, nd) for floats (correctly rounded); ints unchanged
pub fn vround(x: &V, nd: usize) -> V { if x.is_int() { x.clone() } else { V::Float(fmt_fixed(x.num(), nd, false).parse().unwrap_or(x.num())) } }
/// Python round(x) -> int, half to even
pub fn vround0(x: &V) -> V {
    if x.is_int() { return x.clone(); }
    let f = x.num();
    let r = f.round();
    let r = if (f - f.trunc()).abs() == 0.5 { 2.0 * (f / 2.0).round() } else { r };
    V::Int(r as i64)
}
pub fn vceil(x: &V) -> V { if x.is_int() { x.clone() } else { V::Int(x.num().ceil() as i64) } }

/// f"{x:.{nd}f}" / f"{x:,.{nd}f}"
pub fn fmt_fixed(x: f64, nd: usize, comma: bool) -> String {
    let s = format!("{:.*}", nd, x);
    if !comma { return s; }
    let (neg, body) = if let Some(b) = s.strip_prefix('-') { (true, b) } else { (false, s.as_str()) };
    let (ip, fp) = match body.find('.') { Some(i) => (&body[..i], &body[i..]), None => (body, "") };
    let mut o = String::new();
    for (k, c) in ip.chars().enumerate() {
        if k > 0 && (ip.len() - k) % 3 == 0 { o.push(','); }
        o.push(c);
    }
    format!("{}{}{}", if neg { "-" } else { "" }, o, fp)
}
pub fn fmt_signed(x: i64) -> String { if x >= 0 { format!("+{x}") } else { x.to_string() } }

/// Python repr / str of a float (shortest round-trip digits, fixed for -4 <= exp < 16)
pub fn pyrepr(x: f64) -> String {
    if x.is_nan() { return "nan".into(); }
    if x.is_infinite() { return if x > 0.0 { "inf".into() } else { "-inf".into() }; }
    if x == 0.0 { return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() }; }
    let sci = format!("{:e}", x.abs());          // shortest digits, e.g. "1.55e0"
    let (mant, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let out = if (-4..16).contains(&exp) {
        if exp < 0 { format!("0.{}{}", "0".repeat((-exp - 1) as usize), digits) }
        else if (exp as usize) + 1 >= digits.len() { format!("{}{}.0", digits, "0".repeat(exp as usize + 1 - digits.len())) }
        else { format!("{}.{}", &digits[..exp as usize + 1], &digits[exp as usize + 1..]) }
    } else {
        let m = if digits.len() > 1 { format!("{}.{}", &digits[..1], &digits[1..]) } else { digits.clone() };
        format!("{}e{}{:02}", m, if exp < 0 { "-" } else { "+" }, exp.abs())
    };
    if x < 0.0 { format!("-{out}") } else { out }
}

/// Python "x in container" (list, dict keys, substring)
pub fn vin(x: &V, c: &V) -> bool {
    match c {
        V::Str(s) => matches!(x, V::Str(t) if s.contains(t.as_str())),
        V::Dict(d) => matches!(x, V::Str(t) if d.contains_key(t)),
        V::List(l) => l.iter().any(|y| y == x),
        _ => false,
    }
}

/// Python's built-in sum() (3.12+): ints exact; the first float added plainly, later floats with Neumaier compensation,
/// ints after a float plainly. Use wherever rules.py calls sum().
#[derive(Default)]
pub struct PySum { is_float: bool, i: i64, f: f64, c: f64 }
impl PySum {
    pub fn new() -> PySum { PySum::default() }
    pub fn add(&mut self, x: &V) {
        if !self.is_float {
            if x.is_int() { self.i += x.int(); return; }
            self.is_float = true; self.f = self.i as f64 + x.num(); self.c = 0.0;
            return;
        }
        if x.is_int() { self.f += x.int() as f64; return; }
        let v = x.num();
        let t = self.f + v;
        if self.f.abs() >= v.abs() { self.c += (self.f - t) + v; } else { self.c += (v - t) + self.f; }
        self.f = t;
    }
    pub fn result(&self) -> V {
        if !self.is_float { return V::Int(self.i); }
        let mut r = self.f;
        if self.c != 0.0 && self.c.is_finite() { r += self.c; }
        V::Float(r)
    }
}
pub fn pysum<'a>(xs: impl IntoIterator<Item = &'a V>) -> V { let mut s = PySum::new(); for x in xs { s.add(x); } s.result() }
