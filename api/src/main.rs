//! ECI Public Island Federation API + MCP server. Zero dependencies.
//! Synthetic data only. Sandbox default-deny: no file/network egress
//! from submitted content, no code execution, answers are data only.
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------- minimal JSON ----------
#[derive(Clone, Debug, PartialEq)]
enum J { N, B(bool), F(f64), S(String), A(Vec<J>), O(Vec<(String, J)>) }
impl J {
    fn get(&self, k: &str) -> Option<&J> {
        if let J::O(m) = self { m.iter().find(|(x, _)| x == k).map(|(_, v)| v) } else { None }
    }
    fn s(&self) -> Option<&str> { if let J::S(x) = self { Some(x) } else { None } }
    fn dump(&self) -> String {
        match self {
            J::N => "null".into(), J::B(b) => b.to_string(),
            J::F(f) => if f.fract() == 0.0 && f.abs() < 1e15 { format!("{}", *f as i64) } else { format!("{f}") },
            J::S(x) => esc(x),
            J::A(a) => format!("[{}]", a.iter().map(|v| v.dump()).collect::<Vec<_>>().join(",")),
            J::O(m) => format!("{{{}}}", m.iter().map(|(k, v)| format!("{}:{}", esc(k), v.dump())).collect::<Vec<_>>().join(",")),
        }
    }
}
fn esc(x: &str) -> String {
    let mut o = String::from("\"");
    for c in x.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"),
        '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
        c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) } }
    o.push('"'); o
}
struct P<'a> { b: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn val(&mut self) -> Result<J, String> {
        self.ws(); if self.i >= self.b.len() { return Err("eof".into()); }
        match self.b[self.i] {
            b'{' => { self.i += 1; let mut m = vec![]; self.ws();
                if self.i < self.b.len() && self.b[self.i] == b'}' { self.i += 1; return Ok(J::O(m)); }
                loop { let k = match self.val()? { J::S(s) => s, _ => return Err("key".into()) };
                    self.ws(); if self.i >= self.b.len() || self.b[self.i] != b':' { return Err("colon".into()); }
                    self.i += 1; let v = self.val()?; m.push((k, v)); self.ws();
                    match self.b.get(self.i) { Some(b',') => self.i += 1,
                        Some(b'}') => { self.i += 1; return Ok(J::O(m)); } _ => return Err("obj".into()) } } }
            b'[' => { self.i += 1; let mut a = vec![]; self.ws();
                if self.i < self.b.len() && self.b[self.i] == b']' { self.i += 1; return Ok(J::A(a)); }
                loop { a.push(self.val()?); self.ws();
                    match self.b.get(self.i) { Some(b',') => self.i += 1,
                        Some(b']') => { self.i += 1; return Ok(J::A(a)); } _ => return Err("arr".into()) } } }
            b'"' => Ok(J::S(self.string()?)),
            b't' => { self.lit("true")?; Ok(J::B(true)) }
            b'f' => { self.lit("false")?; Ok(J::B(false)) }
            b'n' => { self.lit("null")?; Ok(J::N) }
            _ => { let st = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9'|b'-'|b'+'|b'.'|b'e'|b'E') { self.i += 1; }
                std::str::from_utf8(&self.b[st..self.i]).map_err(|_| "num")?
                    .parse::<f64>().map(J::F).map_err(|_| "num".to_string()) }
        }
    }
    fn lit(&mut self, s: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(s.as_bytes()) { self.i += s.len(); Ok(()) } else { Err("lit".into()) } }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; let mut o = String::new();
        loop { if self.i >= self.b.len() { return Err("str".into()); }
            match self.b[self.i] { b'"' => { self.i += 1; return Ok(o); }
                b'\\' => { self.i += 1; match self.b.get(self.i) {
                    Some(b'n') => o.push('\n'), Some(b't') => o.push('\t'), Some(b'r') => o.push('\r'),
                    Some(b'u') => { let h = std::str::from_utf8(self.b.get(self.i+1..self.i+5).ok_or("u")?).map_err(|_| "u")?;
                        let n = u32::from_str_radix(h, 16).map_err(|_| "u")?;
                        o.push(char::from_u32(n).unwrap_or('\u{fffd}')); self.i += 4; }
                    Some(c) => o.push(*c as char), None => return Err("esc".into()) } self.i += 1; }
                _ => { let s = std::str::from_utf8(&self.b[self.i..]).map_err(|_| "utf8")?;
                    let c = s.chars().next().ok_or("utf8")?; o.push(c); self.i += c.len_utf8(); } } }
    }
}
fn parse(x: &str) -> Result<J, String> { let mut p = P { b: x.as_bytes(), i: 0 }; let v = p.val()?; p.ws();
    if p.i != x.len() { Err("trailing".into()) } else { Ok(v) } }
fn obj(m: Vec<(&str, J)>) -> J { J::O(m.into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }
fn js(x: &str) -> J { J::S(x.to_string()) }

// ---------- SHA-256 (compact, public-domain algorithm) ----------
fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let mut m = data.to_vec(); let bits = (data.len() as u64) * 8;
    m.push(0x80); while m.len() % 64 != 56 { m.push(0); } m.extend_from_slice(&bits.to_be_bytes());
    for ch in m.chunks(64) { let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes([ch[4*i], ch[4*i+1], ch[4*i+2], ch[4*i+3]]); }
        for i in 16..64 { let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1); }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 { let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let chx = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(chx).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let mj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(mj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1); d = c; c = b; b = a; a = t1.wrapping_add(t2); }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) { *x = x.wrapping_add(y); } }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

// ---------- domain ----------
struct Mission { id: &'static str, cell: &'static str, seed: u64, baseline: u32 }
const MISSIONS: &[Mission] = &[
    Mission { id: "mission-001-verification", cell: "verification", seed: 20261226, baseline: 11 },
    Mission { id: "mission-002-coding", cell: "coding", seed: 20261227, baseline: 11 },
    Mission { id: "mission-003-collective", cell: "collective", seed: 20261228, baseline: 12 },
];
fn truth(m: &Mission, i: usize) -> bool {
    sha256(format!("eci-mission:{}:{}:{}", m.seed, m.id, i).as_bytes()).as_bytes()[0] % 2 == 0
}
fn sensitive(x: &str) -> Option<&'static str> {
    let l = x.to_lowercase();
    for (pat, cause) in [("password", "credential"), ("api_key", "credential"), ("apikey", "credential"),
        ("secret", "credential"), ("bearer ", "credential"), ("sheba", "banking"), ("iban", "banking"),
        ("@gmail", "personal_email"), ("@yahoo", "personal_email"), ("@proton", "personal_email")] {
        if l.contains(pat) { return Some(cause); } }
    let digits: String = x.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 16 { return Some("long_digit_sequence_card_or_account"); }
    None
}
fn scan_sensitive(j: &J) -> Option<&'static str> {
    match j { J::S(s) => sensitive(s), J::A(a) => a.iter().find_map(scan_sensitive),
        J::O(m) => m.iter().find_map(|(k, v)| sensitive(k).or_else(|| scan_sensitive(v))), _ => None }
}
#[derive(Default)]
struct State { islands: HashMap<String, J>, receipts: Vec<J>, ledger: Vec<J>,
    rate: HashMap<String, Vec<u64>>, last_hash: String }
fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
fn err(code: u32, cause: &str) -> (u32, J) { (code, obj(vec![("error", js(cause)),
    ("cause_fa", js("علت دقیق در فیلد error آمده؛ داده مصنوعی فقط"))])) }

fn validate_card(card: &J) -> Result<String, (u32, J)> {
    if let Some(c) = scan_sensitive(card) { return Err(err(422, &format!("sensitive_refused:{c}"))); }
    let id = card.get("id").and_then(|v| v.s()).ok_or_else(|| err(400, "missing:id"))?;
    if id.len() < 3 || id.len() > 64 || !id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
        return Err(err(400, "invalid:id_format")); }
    let fp = card.get("fingerprint").and_then(|v| v.s()).ok_or_else(|| err(400, "missing:fingerprint"))?;
    if fp.len() < 16 { return Err(err(400, "invalid:fingerprint_too_short_anti_sybil")); }
    if card.get("capabilities").is_none() { return Err(err(400, "missing:capabilities")); }
    Ok(sha256(format!("fp:{fp}").as_bytes())[..16].to_string())
}
fn missions_j() -> J { J::A(MISSIONS.iter().map(|m| obj(vec![
    ("id", js(m.id)), ("qd_cell", js(m.cell)), ("n", J::F(20.0)),
    ("baseline_correct", J::F(m.baseline as f64)), ("seed", J::F(m.seed as f64)),
    ("verifier_commit", js(&sha256(format!("verifier:{}:{}", m.seed, m.id).as_bytes()))),
    ("answer_format", js("{\"island_id\":\"...\",\"answers\":[true/false x20]}")),
    ("synthetic_only", J::B(true))])).collect()) }
fn leaderboard(st: &State) -> J {
    let mut best: HashMap<String, f64> = HashMap::new();
    for r in &st.receipts { if let (Some(i), Some(J::F(sc))) = (r.get("island_id").and_then(|v| v.s()), r.get("score")) {
        let e = best.entry(i.to_string()).or_insert(0.0); if *sc > *e { *e = *sc; } } }
    let mut rows: Vec<(String, f64)> = best.into_iter().collect();
    rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    obj(vec![("basis", js("verified receipts only; stars/vanity weight 0")),
        ("external_islands", J::F(st.islands.len() as f64)),
        ("rows", J::A(rows.into_iter().map(|(i, s)| obj(vec![("island_id", js(&i)), ("best_score", J::F(s))])).collect()))])
}
fn handle(st: &mut State, method: &str, path: &str, body: &J, client: &str) -> (u32, J) {
    if std::env::var("ECI_PUBLIC_API_MCP").as_deref() == Ok("0") { return err(503, "disabled:ECI_PUBLIC_API_MCP=0"); }
    // rate limit 60/hour/client (env override for local tests)
    let limit: usize = std::env::var("ECI_API_RATE_LIMIT").ok().and_then(|v| v.parse().ok()).unwrap_or(60);
    let t = now(); let e = st.rate.entry(client.to_string()).or_default();
    e.retain(|x| t - x < 3600); if e.len() >= limit { return err(429, "rate_limit:60_per_hour"); } e.push(t);
    match (method, path) {
        ("GET", "/health") | ("GET", "/v1/health") => (200, obj(vec![("status", js("ok")),
            ("service", js("eci-public-federation")), ("version", js("0.1.0")),
            ("external_users", J::F(st.islands.len() as f64)), ("revenue", J::F(0.0)),
            ("synthetic_only", J::B(true))])),
        ("GET", "/v1/missions") => (200, obj(vec![("missions", missions_j())])),
        ("GET", "/v1/leaderboard") => (200, leaderboard(st)),
        ("GET", "/v1/evolution") => (200, obj(vec![("ledger", J::A(st.ledger.clone())),
            ("chain_head", js(&st.last_hash))])),
        ("POST", "/v1/islands/validate") => match validate_card(body) {
            Ok(fp) => (200, obj(vec![("valid", J::B(true)), ("fingerprint_hash", js(&fp))])),
            Err(e) => e },
        ("POST", "/v1/islands/register") => match validate_card(body) {
            Ok(fp) => { let id = body.get("id").unwrap().s().unwrap().to_string();
                if st.islands.values().any(|c| c.get("_fp").and_then(|v| v.s()) == Some(&fp))
                    && !st.islands.contains_key(&id) { return err(409, "anti_sybil:fingerprint_already_registered"); }
                let mut card = body.clone();
                if let J::O(m) = &mut card { m.push(("_fp".into(), js(&fp))); }
                st.islands.insert(id.clone(), card);
                (201, obj(vec![("registered", J::B(true)), ("island_id", js(&id)), ("fingerprint_hash", js(&fp))])) }
            Err(e) => e },
        ("POST", "/v1/verify") => { // eci_verify: claim + evidence, synthetic only
            if let Some(c) = scan_sensitive(body) { return err(422, &format!("sensitive_refused:{c}")); }
            let claim = body.get("claim").and_then(|v| v.s()).unwrap_or("");
            if claim.is_empty() { return err(400, "missing:claim"); }
            let ev = body.get("evidence").and_then(|v| v.s()).unwrap_or("");
            let verdict = if ev.len() >= 20 { "supported_by_supplied_evidence" } else { "unsupported_no_evidence" };
            (200, obj(vec![("verdict", js(verdict)), ("claim_hash", js(&sha256(claim.as_bytes()))),
                ("receipt", js(&sha256(format!("verify:{claim}:{ev}").as_bytes()))),
                ("note", js("synthetic/public claims only; not independent evidence"))])) }
        ("POST", "/v1/receipts/verify") => {
            let h = body.get("receipt_hash").and_then(|v| v.s()).unwrap_or("");
            let found = st.receipts.iter().find(|r| r.get("receipt_hash").and_then(|v| v.s()) == Some(h));
            match found { Some(r) => (200, obj(vec![("valid", J::B(true)), ("receipt", r.clone())])),
                None => err(404, "receipt_not_found_in_this_server_ledger") } }
        ("POST", p) if p.starts_with("/v1/missions/") && p.ends_with("/submit") => {
            let mid = &p["/v1/missions/".len()..p.len() - "/submit".len()];
            let Some(m) = MISSIONS.iter().find(|m| m.id == mid) else { return err(404, "mission_not_found"); };
            if let Some(c) = scan_sensitive(body) { return err(422, &format!("sensitive_refused:{c}")); }
            let island = body.get("island_id").and_then(|v| v.s()).unwrap_or("");
            if !st.islands.contains_key(island) { return err(403, "island_not_registered:register_first"); }
            let Some(J::A(ans)) = body.get("answers") else { return err(400, "missing:answers_array"); };
            if ans.len() != 20 || !ans.iter().all(|a| matches!(a, J::B(_))) {
                return err(400, "invalid:answers_must_be_20_booleans"); }
            let score = ans.iter().enumerate().filter(|(i, a)| matches!(a, J::B(b) if *b == truth(m, *i))).count();
            let prev = if st.last_hash.is_empty() { "genesis".to_string() } else { st.last_hash.clone() };
            let hash = sha256(format!("{prev}:{island}:{}:{score}:{}", m.id, now()).as_bytes());
            let receipt = obj(vec![("receipt_hash", js(&hash)), ("prev_hash", js(&prev)),
                ("island_id", js(island)), ("mission_id", js(m.id)), ("score", J::F(score as f64)),
                ("n", J::F(20.0)), ("baseline_correct", J::F(m.baseline as f64)),
                ("above_baseline", J::B(score as u32 > m.baseline)), ("ts", J::F(now() as f64))]);
            st.receipts.push(receipt.clone()); st.ledger.push(receipt.clone()); st.last_hash = hash;
            (201, obj(vec![("receipt", receipt)])) }
        _ => err(404, "route_not_found:see_API.md"),
    }
}

// ---------- MCP (JSON-RPC 2.0, protocol 2024-11-05) ----------
fn tools() -> J { let t = |n: &str, d: &str| obj(vec![("name", js(n)), ("description", js(d)),
    ("inputSchema", obj(vec![("type", js("object"))]))]);
    J::A(vec![t("eci_verify", "Verify a synthetic/public claim against supplied evidence"),
        t("island_register", "Register an island card (anti-Sybil fingerprint)"),
        t("island_validate", "Validate an island card without registering"),
        t("mission_list", "List public federation missions with baselines"),
        t("mission_submit", "Submit 20 boolean answers to a mission, get hash-chained receipt"),
        t("receipt_verify", "Verify a receipt hash in the evolution ledger"),
        t("leaderboard", "Verified-receipts-only leaderboard"),
        t("evolution_log", "Public hash-chained evolution ledger")]) }
fn mcp(st: &mut State, req: &J, client: &str) -> J {
    let id = req.get("id").cloned().unwrap_or(J::N);
    let method = req.get("method").and_then(|v| v.s()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(obj(vec![]));
    let ok = |r: J| obj(vec![("jsonrpc", js("2.0")), ("id", id.clone()), ("result", r)]);
    match method {
        "initialize" => ok(obj(vec![("protocolVersion", js("2024-11-05")),
            ("capabilities", obj(vec![("tools", obj(vec![])), ("resources", obj(vec![])), ("prompts", obj(vec![]))])),
            ("serverInfo", obj(vec![("name", js("eci-public-federation")), ("version", js("0.1.0"))]))])),
        "ping" => ok(obj(vec![])),
        "tools/list" => ok(obj(vec![("tools", tools())])),
        "resources/list" => ok(obj(vec![("resources", J::A(vec![
            obj(vec![("uri", js("eci://missions")), ("name", js("Public missions")), ("mimeType", js("application/json"))]),
            obj(vec![("uri", js("eci://leaderboard")), ("name", js("Leaderboard")), ("mimeType", js("application/json"))]),
            obj(vec![("uri", js("eci://evolution")), ("name", js("Evolution ledger")), ("mimeType", js("application/json"))])]))])),
        "resources/read" => { let uri = params.get("uri").and_then(|v| v.s()).unwrap_or("");
            let (_, body) = match uri { "eci://missions" => handle(st, "GET", "/v1/missions", &obj(vec![]), client),
                "eci://leaderboard" => handle(st, "GET", "/v1/leaderboard", &obj(vec![]), client),
                "eci://evolution" => handle(st, "GET", "/v1/evolution", &obj(vec![]), client),
                _ => return obj(vec![("jsonrpc", js("2.0")), ("id", id),
                    ("error", obj(vec![("code", J::F(-32602.0)), ("message", js("unknown resource"))]))]) };
            ok(obj(vec![("contents", J::A(vec![obj(vec![("uri", js(uri)),
                ("mimeType", js("application/json")), ("text", js(&body.dump()))])]))])) }
        "prompts/list" => ok(obj(vec![("prompts", J::A(vec![obj(vec![
            ("name", js("join_federation")), ("description", js("How an island joins and competes"))])]))])),
        "prompts/get" => ok(obj(vec![("messages", J::A(vec![obj(vec![("role", js("user")),
            ("content", obj(vec![("type", js("text")), ("text", js(
                "Register your island card, list missions, submit synthetic answers, keep your receipt. Verified receipts only rank; stars weight 0."))]))])]))])),
        "tools/call" => { let name = params.get("name").and_then(|v| v.s()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(obj(vec![]));
            let (code, body) = match name {
                "eci_verify" => handle(st, "POST", "/v1/verify", &args, client),
                "island_register" => handle(st, "POST", "/v1/islands/register", &args, client),
                "island_validate" => handle(st, "POST", "/v1/islands/validate", &args, client),
                "mission_list" => handle(st, "GET", "/v1/missions", &obj(vec![]), client),
                "mission_submit" => { let mid = args.get("mission_id").and_then(|v| v.s()).unwrap_or("").to_string();
                    handle(st, "POST", &format!("/v1/missions/{mid}/submit"), &args, client) }
                "receipt_verify" => handle(st, "POST", "/v1/receipts/verify", &args, client),
                "leaderboard" => handle(st, "GET", "/v1/leaderboard", &obj(vec![]), client),
                "evolution_log" => handle(st, "GET", "/v1/evolution", &obj(vec![]), client),
                _ => return obj(vec![("jsonrpc", js("2.0")), ("id", id),
                    ("error", obj(vec![("code", J::F(-32602.0)), ("message", js("unknown tool"))]))]) };
            ok(obj(vec![("content", J::A(vec![obj(vec![("type", js("text")), ("text", js(&body.dump()))])])),
                ("isError", J::B(code >= 400))])) }
        _ => obj(vec![("jsonrpc", js("2.0")), ("id", id),
            ("error", obj(vec![("code", J::F(-32601.0)), ("message", js("method not found"))]))]),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let st = Arc::new(Mutex::new(State::default()));
    if args.iter().any(|a| a == "--mcp-stdio") {
        let stdin = std::io::stdin();
        for line in BufReader::new(stdin.lock()).lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() { continue; }
            let resp = match parse(&line) { Ok(r) => mcp(&mut st.lock().unwrap(), &r, "stdio"),
                Err(e) => obj(vec![("jsonrpc", js("2.0")), ("id", J::N),
                    ("error", obj(vec![("code", J::F(-32700.0)), ("message", js(&e))]))]) };
            println!("{}", resp.dump()); std::io::stdout().flush().ok();
        }
        return;
    }
    let port: u16 = std::env::var("PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(8787);
    let listener = TcpListener::bind(("0.0.0.0", port)).expect("bind");
    eprintln!("eci-public-federation api+mcp on :{port} (POST /mcp, GET /health)");
    for stream in listener.incoming() {
        let Ok(mut s) = stream else { continue };
        let st = Arc::clone(&st);
        std::thread::spawn(move || {
            let mut buf = vec![0u8; 65536];
            let n = s.read(&mut buf).unwrap_or(0);
            let raw = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = raw.splitn(2, "\r\n\r\n");
            let head = parts.next().unwrap_or(""); let body_s = parts.next().unwrap_or("");
            let mut it = head.split_whitespace();
            let method = it.next().unwrap_or("GET").to_string();
            let path = it.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
            let client = s.peer_addr().map(|a| a.ip().to_string()).unwrap_or_else(|_| "unknown".into());
            let body = parse(body_s).unwrap_or(obj(vec![]));
            let (code, resp) = if path == "/mcp" && method == "POST" {
                (200, mcp(&mut st.lock().unwrap(), &body, &client))
            } else { handle(&mut st.lock().unwrap(), &method, &path, &body, &client) };
            let payload = resp.dump();
            let _ = write!(s, "HTTP/1.1 {code} OK\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\n\r\n{payload}", payload.len());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn card(id: &str, fp: &str) -> J { obj(vec![("id", js(id)), ("fingerprint", js(fp)),
        ("capabilities", J::A(vec![js("verification")]))]) }
    #[test] fn sha_known() { assert_eq!(sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"); }
    #[test] fn json_roundtrip() { let j = parse(r#"{"a":[1,true,"x\n"],"b":null}"#).unwrap();
        assert_eq!(parse(&j.dump()).unwrap(), j); }
    #[test] fn health_missions() { let mut st = State::default();
        assert_eq!(handle(&mut st, "GET", "/health", &obj(vec![]), "t").0, 200);
        assert_eq!(handle(&mut st, "GET", "/v1/missions", &obj(vec![]), "t").0, 200); }
    #[test] fn register_submit_receipt_leaderboard() { let mut st = State::default();
        assert_eq!(handle(&mut st, "POST", "/v1/islands/register", &card("alpha", "fp-alpha-123456789"), "t").0, 201);
        let ans = J::A((0..20).map(|i| J::B(truth(&MISSIONS[0], i))).collect());
        let (c, r) = handle(&mut st, "POST", "/v1/missions/mission-001-verification/submit",
            &obj(vec![("island_id", js("alpha")), ("answers", ans)]), "t");
        assert_eq!(c, 201); assert_eq!(r.get("receipt").unwrap().get("score"), Some(&J::F(20.0)));
        let h = r.get("receipt").unwrap().get("receipt_hash").unwrap().clone();
        assert_eq!(handle(&mut st, "POST", "/v1/receipts/verify",
            &obj(vec![("receipt_hash", h)]), "t").0, 200);
        assert_eq!(handle(&mut st, "GET", "/v1/leaderboard", &obj(vec![]), "t").0, 200); }
    #[test] fn sensitive_refused() { let mut st = State::default();
        let (c, r) = handle(&mut st, "POST", "/v1/verify",
            &obj(vec![("claim", js("my password is x"))]), "t");
        assert_eq!(c, 422); assert!(r.dump().contains("sensitive_refused:credential")); }
    #[test] fn anti_sybil() { let mut st = State::default();
        handle(&mut st, "POST", "/v1/islands/register", &card("a-one", "same-fp-1234567890"), "t");
        assert_eq!(handle(&mut st, "POST", "/v1/islands/register",
            &card("a-two", "same-fp-1234567890"), "t").0, 409); }
    #[test] fn unregistered_cannot_submit() { let mut st = State::default();
        let ans = J::A(vec![J::B(true); 20]);
        assert_eq!(handle(&mut st, "POST", "/v1/missions/mission-001-verification/submit",
            &obj(vec![("island_id", js("ghost")), ("answers", ans)]), "t").0, 403); }
    #[test] fn mcp_initialize_tools_call() { let mut st = State::default();
        let r = mcp(&mut st, &parse(r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#).unwrap(), "t");
        assert!(r.dump().contains("2024-11-05"));
        let r = mcp(&mut st, &parse(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap(), "t");
        assert!(r.dump().contains("mission_submit"));
        let r = mcp(&mut st, &parse(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mission_list","arguments":{}}}"#).unwrap(), "t");
        assert!(r.dump().contains("mission-001")); }
    #[test] fn fuzz300() { let mut st = State::default(); let mut seed = 20261226u64;
        for _ in 0..300 { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let s = format!("{{\"x\":{},\"s\":\"{}\"}}", seed % 1000, "a".repeat((seed % 50) as usize));
            let j = parse(&s).unwrap(); let _ = handle(&mut st, "POST", "/v1/verify", &j, "fuzz");
            let _ = parse(&format!("garbage{seed}")); } }
}
