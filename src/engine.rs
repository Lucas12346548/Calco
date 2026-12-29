//! Moteur de calcul. Décimal exact sur 28 chiffres, bascule en f64 si le nombre sort de cette plage.
use rust_decimal::prelude::*;

/// Marque la place du dernier résultat dans une expression.
pub const ANS: char = 'A';
const MAX_LEN: usize = 120;
/// Fonctions, une lettre chacune dans l'expression, toujours suivies d'une parenthèse.
const FUNCS: [(char, &str); 8] =
    [('s', "sin"), ('c', "cos"), ('t', "tan"), ('i', "arcsin"), ('o', "arccos"), ('a', "arctan"), ('n', "ln"), ('g', "log")];

fn func(c: char) -> Option<&'static str> {
    FUNCS.iter().find(|f| f.0 == c).map(|f| f.1)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Val {
    D(Decimal),
    F(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Error {
    Syntax,
    DivZero,
    Domain,
    TooBig,
}

impl Error {
    pub fn message(self) -> &'static str {
        match self {
            Error::Syntax => "Calcul incomplet",
            Error::DivZero => "Division par zéro impossible",
            Error::Domain => "Pas de résultat réel",
            Error::TooBig => "Nombre trop grand",
        }
    }
}

type Res = Result<Val, Error>;

fn pi() -> Decimal {
    Decimal::from_i128_with_scale(3_141_592_653_589_793_238_462_643_383, 27)
}

fn euler() -> Decimal {
    Decimal::from_i128_with_scale(2_718_281_828_459_045_235_360_287_471, 27)
}

impl Val {
    pub fn f(self) -> f64 {
        match self {
            Val::D(d) => d.to_string().parse().unwrap_or(0.0),
            Val::F(f) => f,
        }
    }
    fn is_zero(self) -> bool {
        match self {
            Val::D(d) => d.is_zero(),
            Val::F(f) => f == 0.0,
        }
    }
    fn neg(self) -> Val {
        match self {
            Val::D(d) => Val::D(-d),
            Val::F(f) => Val::F(-f),
        }
    }
}

/// Valeur exacte au format texte, pour la relire plus tard.
pub fn store(v: Val) -> String {
    match v {
        Val::D(d) => format!("d{d}"),
        Val::F(f) => format!("f{:016x}", f.to_bits()),
    }
}
pub fn unstore(t: &str) -> Option<Val> {
    if let Some(d) = t.strip_prefix('d') {
        return Decimal::from_str(d).ok().map(Val::D);
    }
    let f = f64::from_bits(u64::from_str_radix(t.strip_prefix('f')?, 16).ok()?);
    f.is_finite().then_some(Val::F(f))
}

fn float(f: f64) -> Res {
    if f.is_nan() {
        Err(Error::Domain)
    } else if f.is_infinite() {
        Err(Error::TooBig)
    } else {
        Ok(Val::F(f))
    }
}

/// Garde un résultat décimal seulement s'il reste assez de chiffres significatifs.
fn precise(d: Decimal) -> bool {
    d.abs() >= Decimal::new(1, 10)
}

pub fn add(a: Val, b: Val) -> Res {
    if let (Val::D(x), Val::D(y)) = (a, b) {
        if let Some(r) = x.checked_add(y) {
            // Un reste 22 ordres de grandeur sous les termes vient d'un arrondi.
            let floor = x.abs().max(y.abs()).checked_mul(Decimal::new(1, 22));
            if floor.is_some_and(|f| r.abs() <= f && !f.is_zero()) {
                return Ok(Val::D(Decimal::ZERO));
            }
            return Ok(Val::D(r));
        }
    }
    let (x, y) = (a.f(), b.f());
    let r = x + y;
    if r.abs() < x.abs().max(y.abs()) * 1e-15 {
        return Ok(Val::F(0.0));
    }
    float(r)
}

pub fn mul(a: Val, b: Val) -> Res {
    if a.is_zero() || b.is_zero() {
        return Ok(Val::D(Decimal::ZERO));
    }
    if let (Val::D(x), Val::D(y)) = (a, b) {
        if let Some(r) = x.checked_mul(y).filter(|r| precise(*r)) {
            return Ok(Val::D(r));
        }
    }
    float(a.f() * b.f())
}

pub fn div(a: Val, b: Val) -> Res {
    if b.is_zero() {
        return Err(Error::DivZero);
    }
    if a.is_zero() {
        return Ok(Val::D(Decimal::ZERO));
    }
    if let (Val::D(x), Val::D(y)) = (a, b) {
        if let Some(r) = x.checked_div(y).filter(|r| precise(*r)) {
            return Ok(Val::D(r));
        }
    }
    float(a.f() / b.f())
}

fn sqrt(v: Val) -> Res {
    if v.is_zero() {
        return Ok(Val::D(Decimal::ZERO));
    }
    if v.f() < 0.0 {
        return Err(Error::Domain);
    }
    if let Val::D(n) = v {
        if let Some(mut x) = Decimal::from_f64_retain(v.f().sqrt()).filter(|x| precise(*x)) {
            let half = Decimal::new(5, 1);
            for _ in 0..3 {
                match n.checked_div(x).and_then(|q| q.checked_add(x)).and_then(|s| s.checked_mul(half)) {
                    Some(next) => x = next,
                    None => return float(v.f().sqrt()),
                }
            }
            // Retrouve la racine exacte quand elle existe.
            let r = x.round_dp(14);
            if r.checked_mul(r) == Some(n) {
                x = r;
            }
            return Ok(Val::D(x.normalize()));
        }
    }
    float(v.f().sqrt())
}

fn pow(a: Val, b: Val) -> Res {
    if b.is_zero() {
        return Ok(Val::D(Decimal::ONE));
    }
    if a.is_zero() {
        return if b.f() < 0.0 { Err(Error::DivZero) } else { Ok(a) };
    }
    if let (Val::D(_), Val::D(e)) = (a, b) {
        if e == Decimal::new(5, 1) {
            return sqrt(a);
        }
        if e.fract().is_zero() && e.abs() <= Decimal::from(1000) {
            // Un exposant négatif sur un nombre géant donne un résultat trop petit, donc zéro.
            let tiny = e.is_sign_negative();
            let huge = |r: Res| match r {
                Err(Error::TooBig) if tiny => Ok(None),
                r => r.map(Some),
            };
            let mut n = e.abs().to_u32().unwrap_or(0);
            let (mut base, mut acc) = (a, Val::D(Decimal::ONE));
            while n > 0 {
                if n & 1 == 1 {
                    let Some(v) = huge(mul(acc, base))? else { return Ok(Val::D(Decimal::ZERO)) };
                    acc = v;
                }
                n >>= 1;
                if n > 0 {
                    let Some(v) = huge(mul(base, base))? else { return Ok(Val::D(Decimal::ZERO)) };
                    base = v;
                }
            }
            return if e.is_sign_negative() { div(Val::D(Decimal::ONE), acc) } else { Ok(acc) };
        }
    }
    float(a.f().powf(b.f()))
}

/// Angle en quinzièmes de degré près : `Some(k)` si c'est exactement k × 15°, et l'angle en radians.
fn angle(v: Val, rad: bool) -> (Option<i32>, f64) {
    let Val::D(d) = v else { return (None, if rad { v.f() } else { (v.f() % 360.0).to_radians() }) };
    let deg = if rad { d.checked_mul(Decimal::from(180)).and_then(|d| d.checked_div(pi())) } else { Some(d) };
    let Some(r) = deg.map(|d| d % Decimal::from(360)) else { return (None, v.f()) };
    let k = (r / Decimal::from(15)).round();
    let exact = (r - k * Decimal::from(15)).abs() < Decimal::new(1, 18);
    (k.to_i32().filter(|_| exact).map(|k| k.rem_euclid(24)), Val::D(r).f().to_radians())
}
/// Sinus de k × 15°, quand il s'écrit avec des chiffres simples.
fn simple_sin(k: i32) -> Option<Val> {
    Some(Val::D(Decimal::new(match k.rem_euclid(24) {
        0 | 12 => 0,
        2 | 10 => 5,
        6 => 10,
        14 | 22 => -5,
        18 => -10,
        _ => return None,
    }, 1).normalize()))
}
/// Un arrondi au dernier chiffre ne doit pas cacher un nombre entier.
fn snap(r: f64, tolerance: f64) -> Res {
    let n = r.round();
    if n != 0.0 && (r - n).abs() < tolerance * n.abs().max(1.0) && n.abs() < 1e15 {
        return Ok(Val::D(Decimal::from(n as i64)));
    }
    float(r)
}

fn apply(f: char, v: Val, rad: bool) -> Res {
    let x = v.f();
    match f {
        's' | 'c' => {
            let (k, a) = angle(v, rad);
            let quarter = if f == 'c' { 6 } else { 0 };
            match k.and_then(|k| simple_sin(k + quarter)) {
                Some(v) => Ok(v),
                None => float(if f == 'c' { a.cos() } else { a.sin() }),
            }
        }
        't' => match angle(v, rad) {
            (Some(0 | 12), _) => Ok(Val::D(Decimal::ZERO)),
            (Some(3 | 15), _) => Ok(Val::D(Decimal::ONE)),
            (Some(9 | 21), _) => Ok(Val::D(-Decimal::ONE)),
            (Some(6 | 18), _) => Err(Error::Domain),
            (_, a) => float(a.tan()),
        },
        'i' | 'o' | 'a' => {
            let r = match f {
                'i' => x.asin(),
                'o' => x.acos(),
                _ => x.atan(),
            };
            if rad { float(r) } else { snap(r.to_degrees(), 1e-13) }
        }
        _ if x <= 0.0 => Err(Error::Domain),
        'n' => snap(x.ln(), 1e-15),
        _ => snap(x.log10(), 1e-15),
    }
}

/// Factorielle : exacte jusqu'à 27, puis approchée jusqu'à 170.
fn factorial(v: Val) -> Res {
    let x = v.f();
    if x < 0.0 || x.fract() != 0.0 || matches!(v, Val::D(d) if !d.fract().is_zero()) {
        return Err(Error::Domain);
    }
    if x > 170.0 {
        return Err(Error::TooBig);
    }
    (1..=x as u32).try_fold(Val::D(Decimal::ONE), |p, n| mul(p, Val::D(n.into())))
}

/// « 2h45 », ou « 2h45h30 » avec des secondes, en heures.
fn read_time(t: &[char]) -> Res {
    let mut total = Decimal::ZERO;
    let mut unit = Decimal::from(3600);
    for part in t.split(|c| *c == 'h') {
        let part: String = part.iter().collect();
        if unit.is_zero() || part.contains(',') {
            return Err(Error::Syntax);
        }
        let n = if part.is_empty() { Decimal::ZERO } else { Decimal::from_str(&part).map_err(|_| Error::TooBig)? };
        total = n.checked_mul(unit).and_then(|n| total.checked_add(n)).ok_or(Error::TooBig)?;
        unit = (unit / Decimal::from(60)).trunc();
    }
    div(Val::D(total), Val::D(Decimal::from(3600)))
}

struct Parser<'a> {
    s: &'a [char],
    i: usize,
    ans: Val,
    /// Angles en radians, sinon en degrés.
    rad: bool,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, c: char) -> bool {
        let ok = self.peek() == Some(c);
        self.i += ok as usize;
        ok
    }

    fn expr(&mut self) -> Res {
        let (mut left, _) = self.term()?;
        while let Some(op @ ('+' | '−')) = self.peek() {
            self.i += 1;
            let (mut right, percent) = self.term()?;
            // 200 + 10 % vaut 220, comme sur une calculatrice de bureau.
            if percent {
                right = mul(left, right)?;
            }
            left = add(left, if op == '−' { right.neg() } else { right })?;
        }
        Ok(left)
    }

    fn term(&mut self) -> Result<(Val, bool), Error> {
        let (mut left, mut percent) = self.unary()?;
        loop {
            match self.peek() {
                Some('×') => {
                    self.i += 1;
                    left = mul(left, self.unary()?.0)?;
                }
                Some('÷') => {
                    self.i += 1;
                    left = div(left, self.unary()?.0)?;
                }
                Some(c) if starts_value(c) && c != ',' => {
                    left = mul(left, self.unary()?.0)?;
                }
                _ => return Ok((left, percent)),
            }
            percent = false;
        }
    }

    fn unary(&mut self) -> Result<(Val, bool), Error> {
        if self.eat('−') {
            let (v, p) = self.unary()?;
            return Ok((v.neg(), p));
        }
        self.power()
    }

    fn power(&mut self) -> Result<(Val, bool), Error> {
        let (base, percent) = self.postfix()?;
        if self.eat('^') {
            let (e, _) = self.unary()?;
            return Ok((pow(base, e)?, false));
        }
        Ok((base, percent))
    }

    fn postfix(&mut self) -> Result<(Val, bool), Error> {
        let mut v = self.primary()?;
        let mut percent = false;
        loop {
            if self.eat('²') {
                v = mul(v, v)?;
                percent = false;
            } else if self.eat('%') {
                v = div(v, Val::D(Decimal::ONE_HUNDRED))?;
                percent = true;
            } else if self.eat('!') {
                v = factorial(v)?;
                percent = false;
            } else {
                return Ok((v, percent));
            }
        }
    }

    fn primary(&mut self) -> Res {
        match self.peek() {
            Some('(') => {
                self.i += 1;
                let v = self.expr()?;
                self.eat(')');
                Ok(v)
            }
            Some('√') => {
                self.i += 1;
                let v = if self.peek() == Some('−') { self.unary()?.0 } else { self.primary()? };
                sqrt(v)
            }
            Some('π') => {
                self.i += 1;
                Ok(Val::D(pi()))
            }
            Some('e') => {
                self.i += 1;
                Ok(Val::D(euler()))
            }
            Some(c) if func(c).is_some() => {
                self.i += 1;
                let v = self.primary()?;
                apply(c, v, self.rad)
            }
            Some(ANS) => {
                self.i += 1;
                Ok(self.ans)
            }
            Some(c) if in_number(c) => {
                let start = self.i;
                while self.peek().is_some_and(in_number) {
                    self.i += 1;
                }
                if self.s[start..self.i].contains(&'h') {
                    return read_time(&self.s[start..self.i]);
                }
                let t: String = self.s[start..self.i].iter().map(|&c| if c == ',' { '.' } else { c }).collect();
                let t = if t.starts_with('.') { format!("0{t}") } else { t };
                let t = t.trim_end_matches('.');
                match Decimal::from_str(t) {
                    Ok(d) if t.bytes().filter(u8::is_ascii_digit).count() <= 28 => Ok(Val::D(d)),
                    _ => float(t.parse().map_err(|_| Error::Syntax)?),
                }
            }
            _ => Err(Error::Syntax),
        }
    }
}

/// Calcule l'expression. Les parenthèses ouvertes et l'opérateur final en trop sont tolérés.
pub fn eval(expr: &[char], ans: Val, rad: bool) -> Res {
    let mut end = expr.len();
    while end > 0 && (matches!(expr[end - 1], '+' | '−' | '×' | '÷' | '^' | '(' | '√') || func(expr[end - 1]).is_some()) {
        end -= 1;
    }
    let mut p = Parser { s: &expr[..end], i: 0, ans, rad };
    let v = p.expr()?;
    if p.i == end { Ok(v) } else { Err(Error::Syntax) }
}

/// Texte brut d'un résultat, avec virgule et sans séparateur de milliers.
pub fn plain(v: Val) -> String {
    let abs = v.f().abs();
    if v.is_zero() {
        return "0".into();
    }
    let too_big = match v {
        Val::D(d) => d.abs() >= Decimal::from(10_000_000_000_000_000u64),
        Val::F(_) => abs >= 1e16,
    };
    if too_big || abs < 1e-9 {
        let s = format!("{:.11e}", v.f());
        let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
        let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m };
        return format!("{m}E{e}").replace('.', ",").replace('-', "−");
    }
    let s = match v {
        Val::D(d) => d.round_sf(16).unwrap_or(d).normalize().to_string(),
        Val::F(f) => {
            let dp = (14 - abs.log10().floor() as i32).max(0) as usize;
            let s = format!("{f:.dp$}");
            if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
        }
    };
    s.replace('.', ",").replace('-', "−")
}

/// Ajoute une espace fine tous les trois chiffres de la partie entière.
fn group(num: &str, out: &mut String) {
    let int_len = num.find([',', 'E']).unwrap_or(num.len());
    for (i, c) in num[..int_len].chars().enumerate() {
        if i > 0 && (int_len - i) % 3 == 0 {
            out.push('\u{202f}');
        }
        out.push(c);
    }
    out.push_str(&num[int_len..]);
}

/// Des heures en clair : « 4h15 », « 0h01m30 ». Arrondi à la seconde.
pub fn format_time(v: Val) -> String {
    let s = (v.f() * 3600.0).round();
    if s.abs() >= 1e13 {
        return format!("{}h", format(v));
    }
    let (sign, s) = (if s < 0.0 { "−" } else { "" }, s.abs() as u64);
    let rest = if s % 60 > 0 { format!("m{:02}", s % 60) } else { String::new() };
    format!("{sign}{}h{:02}{rest}", s / 3600, s / 60 % 60)
}
/// Un résultat, en heures ou en chiffres.
pub fn show(v: Val, hours: bool) -> String {
    if hours { format_time(v) } else { format(v) }
}

pub fn format(v: Val) -> String {
    let s = plain(v);
    let mut out = String::new();
    let digits = match s.strip_prefix('−') {
        Some(rest) => {
            out.push('−');
            rest
        }
        None => &s,
    };
    group(digits, &mut out);
    out
}

fn is_operand_end(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, ',' | 'h' | ')' | '%' | '²' | '!' | 'π' | 'e' | ANS)
}
fn starts_value(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, ',' | 'π' | 'e' | '√' | '(' | ANS) || func(c).is_some()
}
fn in_number(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, ',' | 'h')
}

pub fn pretty(expr: &[char], ans: Val) -> String {
    pretty_at(expr, ans, usize::MAX, false).0
}
/// Le calcul écrit pour l'écran, et la place du curseur dans ce texte.
pub fn pretty_at(expr: &[char], ans: Val, cur: usize, hours: bool) -> (String, usize) {
    let mut out = String::new();
    let mut at = None;
    let mut i = 0;
    while i < expr.len() {
        if i == cur {
            at = Some(out.len());
        }
        let c = expr[i];
        if in_number(c) {
            let start = i;
            while i < expr.len() && in_number(expr[i]) {
                i += 1;
            }
            if expr[start..i].contains(&'h') {
                // Le deuxième « h » sépare les minutes des secondes : il s'écrit « m ».
                if (start + 1..i).contains(&cur) {
                    at = Some(out.len() + cur - start);
                }
                let mut n = 0;
                for &c in &expr[start..i] {
                    n += (c == 'h') as i32;
                    out.push(if c == 'h' && n == 2 { 'm' } else { c });
                }
                continue;
            }
            let n: String = expr[start..i].iter().collect();
            if (start + 1..i).contains(&cur) {
                // Le curseur se place avant l'espace des milliers.
                let int = n.find(',').unwrap_or(n.len());
                let gaps = (1..(cur - start).min(int)).filter(|k| (int - k) % 3 == 0).count();
                at = Some(out.len() + cur - start + gaps * '\u{202f}'.len_utf8());
            }
            group(&n, &mut out);
            continue;
        }
        let binary = matches!(c, '+' | '×' | '÷') || (c == '−' && i > 0 && is_operand_end(expr[i - 1]));
        if binary {
            out.push('\u{2009}');
            out.push(c);
            out.push('\u{2009}');
        } else if c == ANS {
            out.push_str(&show(ans, hours));
        } else if let Some(f) = func(c) {
            out.push_str(f);
        } else {
            out.push(c);
        }
        i += 1;
    }
    let end = out.len();
    (out, at.unwrap_or(end))
}

/// Un état de la saisie, pour revenir en arrière.
#[derive(Clone, PartialEq)]
pub struct Snap {
    expr: Vec<char>,
    cur: usize,
    ans: Val,
    done: bool,
}
impl Snap {
    pub fn is_empty(&self) -> bool {
        self.expr.is_empty()
    }
}

/// Expression en cours de saisie.
pub struct Editor {
    pub expr: Vec<char>,
    /// Place du curseur dans `expr`.
    pub cur: usize,
    /// Autre bout de la sélection. Le premier est le curseur.
    pub anchor: Option<usize>,
    /// Ce qui suit le curseur, mis de côté pendant une modification.
    tail: Vec<char>,
    pub ans: Val,
    /// Vrai juste après « = ».
    pub done: bool,
    /// Angles en radians.
    pub rad: bool,
    /// Calcul d'heures : la virgule écrit « h », les résultats sont en heures et minutes.
    pub hours: bool,
}

impl Default for Editor {
    fn default() -> Self {
        Self { expr: Vec::with_capacity(MAX_LEN + 4), cur: 0, anchor: None, tail: Vec::new(), ans: Val::D(Decimal::ZERO), done: false, rad: false, hours: false }
    }
}

fn balance(s: &[char]) -> i32 {
    s.iter().fold(0, |n, c| n + (*c == '(') as i32 - (*c == ')') as i32)
}

impl Editor {
    pub fn snap(&self) -> Snap {
        Snap { expr: self.expr.clone(), cur: self.cur, ans: self.ans, done: self.done }
    }
    pub fn restore(&mut self, s: Snap) {
        (self.expr, self.cur, self.ans, self.done) = (s.expr, s.cur, s.ans, s.done);
        self.anchor = None;
    }
    /// Le contenu a changé depuis cet état. La place du curseur ne compte pas.
    pub fn differs(&self, s: &Snap) -> bool {
        self.expr != s.expr || self.done != s.done || self.ans != s.ans
    }

    /// Le calcul écrit pour l'écran, et la place du curseur s'il était en `cur`.
    pub fn text_at(&self, cur: usize) -> (String, usize) {
        pretty_at(&self.expr, self.ans, cur, self.hours)
    }
    pub fn text(&self) -> String {
        self.text_at(usize::MAX).0
    }

    /// Modifie le calcul à la place du curseur : `f` ne voit que ce qui est avant.
    fn at_cursor<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        self.tail = self.expr.split_off(self.cur.min(self.expr.len()));
        let r = f(self);
        self.cur = self.expr.len();
        self.expr.append(&mut self.tail);
        r
    }
    /// Début et fin de ce qui est sélectionné.
    pub fn selection(&self) -> Option<(usize, usize)> {
        let a = self.anchor?.min(self.expr.len());
        let b = self.cur.min(self.expr.len());
        (a != b && !self.done).then_some((a.min(b), a.max(b)))
    }
    /// Efface la sélection. Renvoie faux si rien n'est sélectionné.
    pub fn cut(&mut self) -> bool {
        let Some((a, b)) = self.selection() else {
            self.anchor = None;
            return false;
        };
        self.anchor = None;
        self.cur = b;
        self.at_cursor(|e| {
            e.expr.truncate(a);
            // La parenthèse d'une fonction part avec elle.
            if e.last().is_some_and(|c| func(c).is_some()) {
                e.expr.pop();
            }
            // Une parenthèse fermante restée seule n'a plus de sens.
            let mut open = balance(&e.expr);
            e.tail.retain(|c| {
                open += (*c == '(') as i32 - (*c == ')') as i32;
                let alone = open < 0;
                open = open.max(0);
                !alone
            });
            e.mend(Some('×'));
        });
        true
    }
    /// Le nombre touché par le curseur, ou le signe qui le précède.
    pub fn select_word(&mut self) {
        let n = self.expr.len();
        let i = if self.cur < n && (self.cur == 0 || in_number(self.expr[self.cur])) { self.cur } else { self.cur.saturating_sub(1) };
        let (mut a, mut b) = (i, (i + 1).min(n));
        if self.expr.get(i).is_some_and(|c| in_number(*c)) {
            while a > 0 && in_number(self.expr[a - 1]) {
                a -= 1;
            }
            while b < n && in_number(self.expr[b]) {
                b += 1;
            }
        }
        self.go(b);
        self.anchor = Some(a);
    }
    /// Après « = », le résultat redevient des chiffres que l'on peut corriger.
    pub fn open_result(&mut self) {
        if std::mem::take(&mut self.done) && self.expr == [ANS] {
            Self::spell(self.ans, self.hours, &mut self.expr, 0);
            self.cur = self.expr.len();
        }
    }

    pub fn at_end(&self) -> bool {
        self.cur >= self.expr.len()
    }
    /// Entre le nom d'une fonction et sa parenthèse, le curseur ne s'arrête pas.
    pub fn go(&mut self, to: usize) {
        self.cur = to.min(self.expr.len());
        if self.cur > 0 && func(self.expr[self.cur - 1]).is_some() {
            self.cur -= 1;
        }
    }
    pub fn left(&mut self) {
        self.go(self.cur.saturating_sub(1));
    }
    pub fn right(&mut self) {
        let step = 1 + self.expr.get(self.cur).is_some_and(|c| func(*c).is_some()) as usize;
        self.go(self.cur + step);
    }
    /// Efface ce qui suit le curseur.
    pub fn delete(&mut self) {
        if !self.cut() && !self.at_end() {
            self.right();
            self.backspace();
        }
    }

    fn last(&self) -> Option<char> {
        self.expr.last().copied()
    }
    fn after_operand(&self) -> bool {
        self.last().is_some_and(is_operand_end)
    }
    fn number_start(&self) -> usize {
        let tail = self.expr.iter().rev().take_while(|c| in_number(**c)).count();
        self.expr.len() - tail
    }
    /// Fin du nombre commencé avant le curseur.
    fn number_rest(&self) -> &[char] {
        let n = self.tail.iter().take_while(|c| in_number(**c)).count();
        &self.tail[..n]
    }
    pub fn clear(&mut self) {
        self.expr.clear();
        self.cur = 0;
        self.anchor = None;
        self.done = false;
    }

    /// Insère un symbole si la syntaxe le permet. Renvoie faux si la frappe est ignorée.
    pub fn push(&mut self, c: char) -> bool {
        if self.done {
            if starts_value(c) {
                self.clear();
            }
            self.done = false;
        }
        // La frappe remplace la sélection. Une frappe refusée la laisse en place.
        let before = self.selection().map(|_| (self.snap(), self.anchor));
        self.cut();
        if self.expr.len() >= MAX_LEN {
            return false;
        }
        let ok = self.at_cursor(|e| {
            let ok = e.insert(c);
            if ok {
                e.join(c);
            }
            ok
        });
        if let Some((s, anchor)) = before.filter(|_| !ok) {
            self.restore(s);
            self.anchor = anchor;
        }
        ok
    }

    fn insert(&mut self, c: char) -> bool {
        match c {
            '0'..='9' => {
                if self.last().is_some_and(|l| is_operand_end(l) && !in_number(l)) {
                    self.expr.push('×');
                }
                let start = self.number_start();
                if self.expr[start..] == ['0'] {
                    self.expr.pop();
                }
                if self.expr.len() - start + self.number_rest().len() >= 28 {
                    return false;
                }
                // Deux chiffres pour les minutes, deux pour les secondes.
                if let Some(h) = self.expr[start.min(self.expr.len())..].iter().rposition(|c| *c == 'h') {
                    let after = self.number_rest().iter().take_while(|c| **c != 'h').count();
                    if self.expr.len() - start - h - 1 + after >= 2 {
                        return false;
                    }
                }
            }
            ',' | 'h' => {
                let start = self.number_start();
                let has = |x: char| self.expr[start..].iter().chain(self.number_rest()).filter(|c| **c == x).count();
                let full = if c == 'h' { !self.hours || has(',') > 0 || has('h') > 1 || self.last() == Some('h') || self.tail.first() == Some(&'h') } else { has(',') + has('h') > 0 };
                if full {
                    return false;
                }
                if start == self.expr.len() {
                    if self.after_operand() {
                        self.expr.push('×');
                    }
                    self.expr.push('0');
                }
            }
            ')' => {
                if balance(&self.expr) <= 0 || balance(&self.expr) + balance(&self.tail) <= 0 || !self.after_operand() {
                    return false;
                }
            }
            '²' | '%' | '!' => {
                if !self.after_operand() {
                    return false;
                }
            }
            '−' => {
                // Signe négatif permis après ×, ÷, ^, √ et (.
                match self.last() {
                    Some('−') => return false,
                    _ if self.tail.first() == Some(&'−') => return false,
                    Some('+') => {
                        self.expr.pop();
                    }
                    _ => {}
                }
            }
            '+' | '×' | '÷' | '^' => {
                while self.last().is_some_and(|l| matches!(l, '+' | '−' | '×' | '÷' | '^')) {
                    self.expr.pop();
                }
                if self.expr.is_empty() {
                    self.expr.push('0');
                } else if !self.after_operand() {
                    return false;
                }
            }
            c if starts_value(c) && c != ANS => {
                if self.after_operand() {
                    self.expr.push('×');
                }
            }
            _ => return false,
        }
        self.expr.push(c);
        if func(c).is_some() {
            self.expr.push('(');
        }
        true
    }

    /// Accorde ce qui suit le curseur avec le symbole `c` qui vient d'arriver.
    fn join(&mut self, c: char) {
        let Some(&next) = self.tail.first() else { return };
        if matches!(c, '+' | '−' | '×' | '÷' | '^') {
            // Le nouvel opérateur remplace celui qui suivait.
            if matches!(next, '+' | '×' | '÷' | '^') {
                self.tail.remove(0);
            }
        } else if self.after_operand() && starts_value(next) && !(self.last().is_some_and(in_number) && in_number(next)) {
            self.tail.insert(0, '×');
        }
    }

    /// Touche « ( ) » : ouvre ou ferme selon le contexte.
    pub fn paren(&mut self) {
        self.cut();
        let before = &self.expr[..self.cur.min(self.expr.len())];
        let close = !self.done && balance(before) > 0 && balance(&self.expr) > 0 && before.last().is_some_and(|c| is_operand_end(*c));
        self.push(if close { ')' } else { '(' });
    }

    /// 1/x : met le nombre qui précède à la puissance −1.
    pub fn inverse(&mut self) {
        self.anchor = None;
        if self.cur > 0 && is_operand_end(self.expr[self.cur - 1]) {
            "^−1".chars().for_each(|c| _ = self.push(c));
        }
    }

    /// Écrit le dernier résultat avec ses chiffres. Un nombre avec exposant reste entier.
    fn spell(ans: Val, hours: bool, side: &mut Vec<char>, i: usize) -> bool {
        let t = if hours { format_time(ans).replace('m', "h") } else { plain(ans) };
        let ok = !t.contains('E');
        if ok {
            side.splice(i..i + 1, t.chars());
        }
        ok
    }

    pub fn backspace(&mut self) {
        if self.cut() {
            return;
        }
        self.done = false;
        self.at_cursor(|e| {
            if e.last() == Some(ANS) {
                let i = e.expr.len() - 1;
                Self::spell(e.ans, e.hours, &mut e.expr, i);
            }
            let gone = e.expr.pop();
            if gone == Some('(') && e.last().is_some_and(|c| func(c).is_some()) {
                e.expr.pop();
            }
            e.mend(gone);
        });
    }
    /// Après un effacement, recolle les deux côtés du curseur. `gone` revient s'ils ne peuvent pas se toucher.
    fn mend(&mut self, gone: Option<char>) {
        if self.tail.is_empty() && self.expr == ['−'] {
            self.expr.clear();
        }
        // Un résultat collé à un nombre se lirait comme un seul nombre : il en devient un.
        let digits = |c: Option<char>| c.is_some_and(|c| in_number(c) || c == ANS);
        let (last, next) = (self.last(), self.tail.first().copied());
        if digits(last) && digits(next) && (last == Some(ANS) || next == Some(ANS)) {
            let i = self.expr.len() - 1;
            let ok = (last != Some(ANS) || Self::spell(self.ans, self.hours, &mut self.expr, i)) && (next != Some(ANS) || Self::spell(self.ans, self.hours, &mut self.tail, 0));
            if !ok {
                self.expr.extend(gone);
            }
        }
    }

    /// Change le signe du nombre où se trouve le curseur.
    pub fn sign(&mut self) {
        self.done = false;
        self.anchor = None;
        while self.expr.get(self.cur).is_some_and(|c| in_number(*c)) {
            self.cur += 1;
        }
        self.at_cursor(Self::flip);
    }
    fn flip(&mut self) {
        if !self.after_operand() {
            match self.last() {
                Some('−') if self.expr.len() < 2 || !is_operand_end(self.expr[self.expr.len() - 2]) => {
                    self.expr.pop();
                }
                None | Some('×' | '÷' | '^' | '(' | '√') if self.tail.first() != Some(&'−') => self.expr.push('−'),
                _ => {}
            }
            return;
        }
        let mut i = self.expr.len();
        while i > 0 && matches!(self.expr[i - 1], '%' | '²' | '!') {
            i -= 1;
        }
        if i > 0 && self.expr[i - 1] == ')' {
            let mut depth = 0;
            while i > 0 {
                i -= 1;
                depth += (self.expr[i] == ')') as i32 - (self.expr[i] == '(') as i32;
                if depth == 0 {
                    break;
                }
            }
        } else if i > 0 && matches!(self.expr[i - 1], 'π' | 'e' | ANS) {
            i -= 1;
        } else {
            while i > 0 && in_number(self.expr[i - 1]) {
                i -= 1;
            }
        }
        while i > 0 && (self.expr[i - 1] == '√' || func(self.expr[i - 1]).is_some()) {
            i -= 1;
        }
        match i.checked_sub(1).map(|p| self.expr[p]) {
            Some('+') => self.expr[i - 1] = '−',
            Some('−') if i >= 2 && is_operand_end(self.expr[i - 2]) => self.expr[i - 1] = '+',
            Some('−') => {
                self.expr.remove(i - 1);
            }
            _ => self.expr.insert(i, '−'),
        }
    }

    pub fn eval(&self) -> Res {
        eval(&self.expr, self.ans, self.rad)
    }
    pub fn preview(&self) -> Option<Val> {
        let trivial = self.expr.iter().all(|c| in_number(*c) && *c != 'h' || *c == ANS);
        if self.done || trivial {
            return None;
        }
        self.eval().ok()
    }

    pub fn equals(&mut self) -> Result<Option<(String, Val)>, Error> {
        if self.expr.is_empty() || self.done {
            return Ok(None);
        }
        let v = self.eval()?;
        let text = self.text();
        self.set_result(v);
        Ok(Some((text, v)))
    }

    pub fn set_result(&mut self, v: Val) {
        self.ans = v;
        self.expr.clear();
        self.expr.push(ANS);
        self.anchor = None;
        self.cur = 1;
        self.done = true;
    }

    /// Reprend un ancien résultat à la place du curseur.
    pub fn recall(&mut self, v: Val) {
        if self.done || self.expr.is_empty() || self.expr.contains(&ANS) {
            self.set_result(v);
            return;
        }
        self.cut();
        self.ans = v;
        self.at_cursor(|e| {
            if e.after_operand() {
                e.expr.push('×');
            }
            e.expr.push(ANS);
            e.join(ANS);
        });
    }

    /// Colle un calcul ou un nombre écrit ailleurs. Le texte autour est ignoré.
    pub fn paste(&mut self, text: &str) {
        let t: Vec<char> = text.chars().take(MAX_LEN * 2).collect();
        let digit = |i: usize| t.get(i).is_some_and(char::is_ascii_digit);
        let letter = |i: usize| t.get(i).is_some_and(char::is_ascii_alphabetic);
        let minus = |c: Option<&char>| matches!(c, Some('-' | '−' | '–'));
        // Après un résultat, « −5 » est un nouveau nombre, pas une soustraction.
        let first = t.iter().position(|c| !c.is_whitespace()).unwrap_or(0);
        if self.done && minus(t.get(first)) && digit(first + 1) {
            self.clear();
        }
        self.cut();
        let mut i = 0;
        while i < t.len() {
            let c = t[i];
            if c.is_ascii_digit() || matches!(c, ',' | '.') {
                let start = i;
                while digit(i) || matches!(t.get(i), Some(',' | '.')) {
                    i += 1;
                }
                let n = plain_number(&t[start..i]);
                if n.is_empty() {
                    continue;
                }
                if self.hours {
                    // « 2h45 », « 2:45 », « 2 h 45 min » ou « 45 min ».
                    let word = |mut k: usize| {
                        while t.get(k).is_some_and(|c| c.is_whitespace()) {
                            k += 1;
                        }
                        let w: String = t[k..].iter().take_while(|c| c.is_alphabetic()).collect::<String>().to_lowercase();
                        if t.get(k) == Some(&':') { (":".to_string(), k + 1) } else { let n = w.chars().count(); (w, k + n) }
                    };
                    let (w, next) = word(i);
                    let alone = !self.expr[self.number_start()..].contains(&'h');
                    if alone && matches!(w.as_str(), "min" | "mn" | "minutes" | "minute") {
                        "0h".chars().for_each(|c| _ = self.push(c));
                    }
                    n.iter().for_each(|&c| _ = self.push(c));
                    match w.as_str() {
                        "h" | ":" | "heure" | "heures" => _ = self.push('h'),
                        "m" | "min" if !alone && word_digit(&t, next) => _ = self.push('h'),
                        _ => {}
                    }
                    if matches!(w.as_str(), "h" | ":" | "heure" | "heures" | "m" | "min" | "mn" | "minute" | "minutes" | "s" | "sec") {
                        i = next;
                    }
                    continue;
                }
                // 1,5E21 devient (1,5×10^21).
                let sign = matches!(t.get(i + 1), Some('+')) || minus(t.get(i + 1));
                let from = i + 1 + sign as usize;
                let end = (from..t.len()).take_while(|&k| digit(k)).last().map_or(from, |k| k + 1);
                if matches!(t.get(i), Some('e' | 'E')) && end > from && !letter(end) {
                    self.push('(');
                    n.iter().for_each(|&c| _ = self.push(c));
                    "×10^".chars().for_each(|c| _ = self.push(c));
                    if minus(t.get(i + 1)) {
                        self.push('−');
                    }
                    t[from..end].iter().for_each(|&c| _ = self.push(c));
                    self.push(')');
                    i = end;
                } else {
                    n.iter().for_each(|&c| _ = self.push(c));
                }
                continue;
            }
            // « sin(30) » : un nom de fonction suivi d'une parenthèse.
            if c.is_ascii_alphabetic() && (i == 0 || !letter(i - 1)) {
                let word: String = t[i..].iter().take_while(|c| c.is_ascii_alphabetic()).collect::<String>().to_ascii_lowercase();
                let word = if matches!(word.as_str(), "asin" | "acos" | "atan") { format!("arc{}", &word[1..]) } else { word };
                let n = t[i..].iter().take_while(|c| c.is_ascii_alphabetic()).count();
                if let Some(f) = FUNCS.iter().find(|f| f.1 == word && t.get(i + n) == Some(&'(')) {
                    self.push(f.0);
                    i += n + 1;
                    continue;
                }
            }
            // Dans du texte, une lettre n'est pas une touche. Seul un x isolé multiplie.
            let key = match c {
                'x' | 'X' if (i == 0 || !letter(i - 1)) && !letter(i + 1) => Some('×'),
                c if c.is_ascii_alphabetic() => None,
                c => map_char(c),
            };
            if let Some(k) = key.filter(|k| !self.expr.is_empty() || !matches!(k, '+' | '×' | '÷' | '^')) {
                self.push(k);
            }
            i += 1;
        }
    }
}

/// Un chiffre suit, après des espaces.
fn word_digit(t: &[char], from: usize) -> bool {
    t.get(from..).and_then(|t| t.iter().find(|c| !c.is_whitespace())).is_some_and(char::is_ascii_digit)
}

/// Retire les séparateurs de milliers d'un nombre écrit à la française ou à l'anglaise.
fn plain_number(t: &[char]) -> Vec<char> {
    if !t.iter().any(char::is_ascii_digit) {
        return Vec::new();
    }
    let seps: Vec<usize> = (0..t.len()).filter(|&i| !t[i].is_ascii_digit()).collect();
    let both = seps.iter().any(|&i| t[i] == ',') && seps.iter().any(|&i| t[i] == '.');
    // Un seul séparateur, ou deux sortes : le dernier marque les décimales. Sinon, ce sont des milliers.
    let decimal = seps.last().copied().filter(|_| both || seps.len() == 1);
    (0..t.len()).filter(|&i| t[i].is_ascii_digit() || Some(i) == decimal).map(|i| if t[i].is_ascii_digit() { t[i] } else { ',' }).collect()
}

pub fn map_char(c: char) -> Option<char> {
    Some(match c {
        '0'..='9' | '+' | '(' | ')' | '%' | '!' | '^' | '²' | 'π' | '√' | '×' | '÷' | '−' => c,
        ',' | '.' => ',',
        '-' | '–' => '−',
        '*' | 'x' | 'X' => '×',
        '/' | ':' => '÷',
        'p' | 'P' => 'π',
        'r' | 'R' => '√',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc(s: &str) -> String {
        let e: Vec<char> = s.chars().map(|c| map_char(c).unwrap()).collect();
        match eval(&e, Val::D(Decimal::ZERO), false) {
            Ok(v) => plain(v),
            Err(e) => format!("{e:?}"),
        }
    }
    fn keys(ed: &mut Editor, s: &str) {
        for c in s.chars() {
            match c {
                '=' => {
                    ed.equals().unwrap();
                }
                '<' => ed.backspace(),
                's' => ed.sign(),
                'o' => ed.paren(),
                c => {
                    ed.push(map_char(c).unwrap());
                }
            }
        }
    }
    fn typed(s: &str) -> String {
        let mut ed = Editor::default();
        keys(&mut ed, s);
        pretty(&ed.expr, ed.ans).replace(['\u{2009}', '\u{202f}'], "")
    }

    #[test]
    fn calculs() {
        for (e, r) in [
            ("0.1+0.2", "0,3"), ("0.3-0.1-0.2", "0"), ("2+3*4", "14"), ("(2+3)*4", "20"),
            ("10/4", "2,5"), ("1/3", "0,3333333333333333"), ("2/3", "0,6666666666666667"),
            ("1/3*3", "1"), ("1/3*3-1", "0"), ("2^10", "1024"), ("2^3^2", "512"), ("-2^2", "−4"),
            ("-2²", "−4"), ("(-2)²", "4"), ("2^-1", "0,5"), ("√16", "4"), ("√2²", "2"), ("√2*√2-2", "0"),
            ("√√16", "2"), ("√0.25", "0,5"), ("√-4", "Domain"), ("200+10%", "220"), ("200-10%", "180"),
            ("200*10%", "20"), ("50%", "0,5"), ("100+5%*2", "100,1"), ("2π", "6,283185307179586"),
            ("2(3+4)", "14"), ("(2+3)(4)", "20"), ("(2+3", "5"), ("5+", "5"), ("5/0", "DivZero"),
            ("0^-1", "DivZero"), ("9999999999999999+0", "9999999999999999"), ("5*-3", "−15"),
            ("99999999999*99999999999", "9,9999999998E21"), ("10^400", "TooBig"), ("10^30/10^28", "100"),
            ("0.00000001*0.00000001", "1E−16"), ("2^0.5", "1,414213562373095"), ("8^(1/3)", "2"),
            ("1e", "?"), ("0/5", "0"), ("19.99*3", "59,97"), ("1000000/7", "142857,1428571429"),
            ("10^-400", "0"), ("0.1^400", "0"), ("2^-3", "0,125"), ("()", "Syntax"), ("(-8)^(1/3)", "Domain"), ("1-0.9", "0,1"), ("4.35*100", "435"),
        ] {
            if r != "?" {
                assert_eq!(calc(e), r, "{e}");
            }
        }
    }

    #[test]
    fn saisie() {
        for (k, r) in [
            ("007", "7"), ("1..5", "1,5"), (".5", "0,5"), ("5+-3", "5−3"), ("5*-3", "5×−3"), ("5*-+3", "5+3"),
            ("5+*3", "5×3"), ("+5", "0+5"), ("5s", "−5"), ("5ss", "5"), ("5+3s", "5−3"), ("5-3s", "5+3"),
            ("5*3s", "5×−3"), ("5*3ss", "5×3"), ("(5+3)s", "−(5+3)"), ("o5+3o", "(5+3)"), ("1/3=*3=", "1"),
            ("2+3=4", "4"), ("2+3=+4", "5+4"), ("12+30=<", "4"), ("2(3)", "2×(3)"), ("5)", "5"), ("12<<", ""),
            ("s5", "−5"), ("5=s", "−5"), ("√9s", "−√9"), ("%", ""), ("0-5=+1=", "−4"),
        ] {
            assert_eq!(typed(k), r, "{k}");
        }
    }

    #[test]
    fn affichage() {
        let e: Vec<char> = "1234567,8901−12".chars().collect();
        assert_eq!(pretty(&e, Val::F(0.0)), "1\u{202f}234\u{202f}567,8901\u{2009}−\u{2009}12");
        assert_eq!(format(Val::D(Decimal::new(-1234567, 2))), "−12\u{202f}345,67");
        assert_eq!(format(Val::D(Decimal::from(100))), "100");
        let mut ed = Editor::default();
        ed.paste("1.234,56 €");
        assert_eq!(ed.expr.iter().collect::<String>(), "1234,56");
    }

    /// Collage : écritures françaises et anglaises, monnaies, puissances de dix, texte autour.
    #[test]
    fn collage() {
        for (start, text, r) in [
            ("", "1.234,56 €", "1234,56"), ("", "1,234.56", "1234,56"), ("", "1 234,56", "1234,56"), ("", "1\u{202f}234", "1234"),
            ("", "1,234,567", "1234567"), ("", "1.234.567,8", "1234567,8"), ("", "1.5+2,5", "1,5+2,5"), ("", "0.5", "0,5"),
            ("", "100 EUR", "100"), ("", "prix : 12", "÷12"), ("", "3x4", "3×4"), ("", "3 x 4", "3×4"), ("", "2π", "2×π"),
            ("", "9,9999999998E21", "(9,9999999998×10^21)"), ("", "1E−16", "(1×10^−16)"), ("", "2e+3", "(2×10^3)"), ("", "5 euros", "5"),
            ("", "−5", "−5"), ("", "-5", "−5"), ("2+3=", "-5", "−5"), ("2+3=", "+5", "A+5"), ("2+3=", "7", "7"), ("4×", "-5", "4×−5"),
            ("", "", ""), ("", "abc", ""), ("8", "abc", "8"), ("", ".5", "0,5"), ("", "12.", "12,"),
        ] {
            let mut ed = Editor::default();
            keys(&mut ed, start);
            ed.paste(text);
            let got: String = ed.expr.iter().collect();
            assert_eq!(got, if text == "prix : 12" { "12" } else { r }, "{start:?} puis {text:?}");
        }
        // Chaque résultat copié se recolle sans changer de valeur.
        for e in ["99999999999*99999999999", "0.00000001*0.00000001", "1/3", "-7/2", "10^20", "2^0.5", "-(10^25)"] {
            let c: Vec<char> = e.chars().map(|c| map_char(c).unwrap()).collect();
            let v = eval(&c, Val::F(0.0), false).unwrap();
            let mut ed = Editor::default();
            ed.paste(&plain(v).replace('−', "-"));
            assert_eq!(plain(eval(&ed.expr, Val::F(0.0), false).unwrap()), plain(v), "{e}");
        }
    }

    /// Fonctions scientifiques, en degrés puis en radians.
    #[test]
    fn fonctions() {
        for (e, deg, rad) in [
            ("sin(30)", "0,5", "−0,988031624092862"), ("cos(60)", "0,5", "−0,952412980415156"), ("cos(90)", "0", "−0,44807361612917"),
            ("tan(45)", "1", "1,61977519054386"), ("sin(-30)", "−0,5", "0,988031624092862"), ("sin(360)", "0", "0,958915723414307"),
            ("sin(π)", "0,0548036651487895", "0"), ("cos(π/3)", "0,99983297945913", "0,5"), ("sin(π/2)*2", "0,0548242671840886", "2"),
            ("arcsin(0,5)", "30", "0,523598775598299"), ("arccos(-1)", "180", "3,14159265358979"), ("arctan(1)", "45", "0,785398163397448"),
            ("cos(2π)", "0,993993", "1"), ("tan(π/4)", "0,0137", "1"), ("sin(45)²", "0,5", "0,724"),
        ] {
            for (r, want) in [(false, deg), (true, rad)] {
                let mut ed = Editor { rad: r, ..Editor::default() };
                ed.paste(e);
                let got = plain(ed.eval().unwrap());
                assert!(if want.len() < 9 && want.contains(',') { got.starts_with(want) } else { got == want }, "{e} {r} : {got} au lieu de {want}");
            }
        }
        for (e, r) in [
            ("log(1000)", "3"), ("log(0,01)", "−2"), ("ln(1)", "0"), ("5!", "120"), ("0!", "1"), ("27!", "1,08888694504E28"), ("170!", "7,25741561531E306"),
            ("3!²", "36"), ("2+3!", "8"), ("tan(90)", "Domain"), ("ln(0)", "Domain"), ("log(-1)", "Domain"), ("arcsin(2)", "Domain"), ("2,5!", "Domain"),
            ("171!", "TooBig"), ("2sin(30)", "1"), ("sin(30", "0,5"), ("√(sin(90)+3)", "2"), ("2^log(100)", "4"), ("sin(30)+cos(60)", "1"),
        ] {
            let mut ed = Editor::default();
            ed.paste(e);
            assert_eq!(ed.eval().map_or_else(|e| format!("{e:?}"), plain), r, "{e}");
        }
        let mut ed = Editor::default();
        for c in ['n', 'e', ')'] {
            ed.push(c);
        }
        assert_eq!((pretty(&ed.expr, ed.ans).as_str(), plain(ed.eval().unwrap()).as_str()), ("ln(e)", "1"));
        // Effacer la parenthèse enlève toute la fonction. 1/x garde le nombre.
        let mut ed = Editor::default();
        keys(&mut ed, "2+");
        ed.push('s');
        ed.backspace();
        assert_eq!(ed.expr, ['2', '+']);
        keys(&mut ed, "4");
        ed.inverse();
        assert_eq!(plain(ed.eval().unwrap()), "2,25");
    }

    /// Le curseur, noté « | », et ce que devient le calcul quand on tape au milieu.
    #[test]
    fn curseur() {
        for (start, k, r) in [
            ("12|34", "5", "125|34"), ("12|+3", "×", "12×|3"), ("12|+3", "−", "12−|3"), ("12|−3", "−", "12|−3"), ("1|2,5", ",", "1|2,5"),
            ("|12", "3", "3|12"), ("|12", "−", "−|12"), ("12|", "<", "1|"), ("1|2", "<", "|2"), ("12+|3", "<", "12|3"), ("2|(3)", "4", "24|×(3)"),
            ("5+1|2", "s", "5−12|"), ("1|2", "s", "−12|"), ("(2+3|", "o", "(2+3)|"), ("(2|+3)", "o", "(2×(|+3)"), ("2|×3", "²", "2²|×3"),
            ("|2", "π", "π|×2"), ("2×s(30|)", "0", "2×s(300|)"), ("2+s(|30)", "<", "2+|30)"), ("1|2", "d", "1|"), ("|s(30)", "d", "|30)"), ("12|", "d", "12|"),
            ("s(3|)", "L", "s(|3)"), ("s(|3)", "L", "|s(3)"), ("|s(3)", "R", "s(|3)"), ("2|×A", "d", "2|50"), ("A|×3", "d", "50|3"),
        ] {
            let mut ed = Editor { ans: Val::D(Decimal::from(50)), ..Editor::default() };
            ed.cur = start.chars().position(|c| c == '|').unwrap();
            ed.expr = start.chars().filter(|c| *c != '|').collect();
            match k.chars().next().unwrap() {
                '<' => ed.backspace(),
                'd' => ed.delete(),
                's' => ed.sign(),
                'o' => ed.paren(),
                'L' => ed.left(),
                'R' => ed.right(),
                c => _ = ed.push(c),
            }
            let mut got: Vec<char> = ed.expr.clone();
            got.insert(ed.cur, '|');
            assert_eq!(got.iter().collect::<String>(), r, "{start} puis {k}");
        }
        // Place du curseur dans le texte affiché, avec les espaces des milliers.
        let e: Vec<char> = "1234567,89+s(5)".chars().collect();
        let shown: Vec<String> = (0..=e.len()).map(|i| pretty_at(&e, Val::F(0.0), i, false)).map(|(t, at)| t[..at].replace('\u{202f}', " ").replace('\u{2009}', "")).collect();
        assert_eq!(shown[..12], ["", "1", "1 2", "1 23", "1 234", "1 234 5", "1 234 56", "1 234 567", "1 234 567,", "1 234 567,8", "1 234 567,89", "1 234 567,89+"]);
        assert_eq!(shown[15], "1 234 567,89+sin(5)");
    }

    /// Heures, minutes et secondes.
    #[test]
    fn heures() {
        let go = |s: &str| {
            let mut ed = Editor { hours: true, ..Editor::default() };
            s.chars().for_each(|c| _ = ed.push(c));
            (ed.text().replace('\u{2009}', ""), ed.eval().map_or_else(|e| format!("{e:?}"), format_time))
        };
        for (typed, shown, r) in [
            ("2h45+1h30", "2h45+1h30", "4h15"), ("2h+30", "2h+30", "32h00"), ("0h20×3", "0h20×3", "1h00"), ("7h30×5", "7h30×5", "37h30"),
            ("1h30−2h", "1h30−2h", "−0h30"), ("8h÷3", "8h÷3", "2h40"), ("h45", "0h45", "0h45"), ("1h2h3", "1h2m3", "1h02m03"), ("1hh30", "1h30", "1h30"),
            ("1h30h15h9", "1h30m15", "1h30m15"), ("1h456", "1h45", "1h45"), ("0h90", "0h90", "1h30"), ("1h30,5", "1h30", "1h30"), ("1,5h30", "1,530", "1h31m48"), ("0h00h30+0h00h31", "0h00m30+0h00m31", "0h01m01"),
            ("17h45−9h", "17h45−9h", "8h45"), ("10h÷0h20", "10h÷0h20", "30h00"), ("1h+10%", "1h+10%", "1h06"), ("999999h59+0h01", "999999h59+0h01", "1000000h00"),
        ] {
            assert_eq!(go(typed), (shown.to_string(), r.to_string()), "{typed}");
        }
        // Coller des heures écrites de plusieurs façons.
        for (t, r) in [("2h45 + 1h30", "4h15"), ("2:45+1:30", "4h15"), ("2 h 45 min", "2h45"), ("45 min + 15 min", "1h00"), ("1h 5m 30s", "1h05m30"), ("8:30-17:00", "−8h30"), ("3 heures", "3h00"), ("4,25", "4h15"), ("7h30 x 5", "37h30")] {
            let mut ed = Editor { hours: true, ..Editor::default() };
            ed.paste(t);
            assert_eq!(format_time(ed.eval().unwrap()), r, "{t}");
        }
        // Le résultat se prolonge, s'efface chiffre par chiffre, et reste juste hors du mode heures.
        let mut ed = Editor { hours: true, ..Editor::default() };
        "2h45+1h30".chars().for_each(|c| _ = ed.push(c));
        assert_eq!(ed.equals().unwrap().unwrap().0.replace('\u{2009}', ""), "2h45+1h30");
        assert_eq!(ed.text(), "4h15");
        "+0h45".chars().for_each(|c| _ = ed.push(c));
        assert_eq!((ed.text().replace('\u{2009}', "").as_str(), format_time(ed.eval().unwrap()).as_str()), ("4h15+0h45", "5h00"));
        _ = ed.equals();
        ed.backspace();
        assert_eq!(ed.text(), "5h0");
        ed.push('5');
        assert_eq!((ed.text().as_str(), ed.eval().map(plain)), ("5h05", Ok("5,083333333333333".into())));
        ed.hours = false;
        assert!(!ed.push('h') && ed.push('+') && !ed.push('h'));
        // Curseur : une place par signe.
        let e: Vec<char> = "1h30h20+2".chars().collect();
        let at: Vec<usize> = (0..8).map(|i| pretty_at(&e, Val::F(0.0), i, true).1).collect();
        assert_eq!(at, [0, 1, 2, 3, 4, 5, 6, 7]);
    }

    /// Des frappes au hasard ne doivent jamais faire planter le programme.
    #[test]
    fn robustesse() {
        let mut seed = 42u64;
        let mut ed = Editor::default();
        for _ in 0..400_000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            match (seed >> 33) % 47 {
                n @ 0..=9 => { ed.push((b'0' + n as u8) as char); }
                n @ 10..=20 => { ed.push([',', '+', '−', '×', '÷', '^', '²', '%', 'π', '√', ')'][n as usize - 10]); }
                21 => ed.paren(),
                22 => ed.sign(),
                23 | 24 => ed.backspace(),
                25 => { if ed.equals().is_err() { ed.clear() } }
                26 => { let a = ed.ans; ed.recall(a) }
                n @ 27..=33 => ed.go(ed.expr.len().saturating_sub(n as usize - 26)),
                34 => ed.right(),
                35 => ed.delete(),
                36 => { ed.push(FUNCS[(seed >> 50) as usize % 8].0); }
                37 => { ed.push(['e', '!', '('][(seed >> 50) as usize % 3]); }
                38 => ed.inverse(),
                39 | 40 => { ed.push('h'); }
                41 => { if seed >> 58 == 0 { ed.hours = !ed.hours } }
                42 => ed.anchor = Some((seed >> 50) as usize % 40),
                43 => ed.select_word(),
                44 => { ed.cut(); }
                45 => ed.open_result(),
                _ => { if seed >> 60 == 0 { ed.clear() } }
            }
            ed.preview();
            assert!(ed.cur <= ed.expr.len() && ed.expr.len() < 200 && ed.tail.is_empty());
            let (t, at) = ed.text_at(ed.cur);
            assert!(t.is_char_boundary(at) && t == ed.text());
            if let Some((a, b)) = ed.selection() {
                let (a, b) = (ed.text_at(a).1, ed.text_at(b).1);
                assert!(a <= b && t.is_char_boundary(a) && t.is_char_boundary(b));
            }
        }
    }

    /// Sélection : effacer, remplacer, coller dessus, et choisir un nombre d'un double clic.
    #[test]
    fn selection() {
        for (calc, a, b, key, want) in [
            ("125+34×2", 1, 3, '<', "1+34×2"), ("125+34×2", 3, 1, '<', "1+34×2"), ("125+34×2", 3, 6, '<', "125×2"), ("125+34×2", 0, 8, '<', "0"),
            ("125+34×2", 4, 6, '7', "125+7×2"), ("125+34×2", 3, 4, '−', "125−34×2"), ("125+34×2", 0, 3, 'π', "π+34×2"), ("125+34×2", 4, 8, ')', "125+34×2"),
            ("12+3", 2, 4, 'D', "12"), ("s30)+1", 0, 4, '<', "+1"), ("1+(2+3)×4", 2, 7, '9', "1+9×4"), ("12+3", 0, 4, '5', "5"),
        ] {
            let mut ed = Editor::default();
            calc.chars().for_each(|c| _ = ed.push(c));
            ed.go(b);
            ed.anchor = Some(a);
            match key {
                '<' => ed.backspace(),
                'D' => ed.delete(),
                c => _ = ed.push(c),
            }
            let t = if ed.expr.is_empty() { "0".into() } else { ed.text().replace(['\u{2009}', '\u{202f}', ' '], "") };
            assert_eq!(t, want, "{calc} de {a} à {b}, {key}");
            assert_eq!(ed.selection().is_some(), key == ')');
        }
        let mut ed = Editor::default();
        "125+34×2".chars().for_each(|c| _ = ed.push(c));
        for (cur, want) in [(0, (0, 3)), (2, (0, 3)), (3, (0, 3)), (4, (4, 6)), (6, (4, 6)), (7, (7, 8)), (8, (7, 8))] {
            ed.go(cur);
            ed.select_word();
            assert_eq!(ed.selection(), Some(want), "curseur en {cur}");
        }
        ed.anchor = Some(0);
        ed.paste("6+1");
        assert_eq!(ed.text().replace(['\u{2009}', '\u{202f}', ' '], ""), "6+1");
        // Le résultat s'ouvre chiffre par chiffre.
        ed.equals().unwrap();
        ed.open_result();
        assert_eq!((ed.expr.as_slice(), ed.done), (&['7'][..], false));
    }
}
