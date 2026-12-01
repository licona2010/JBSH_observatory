// 로그인·회원 관리 (외부 크레이트 없이 동작하도록 SHA-256을 직접 구현했습니다)
use std::collections::HashMap;
use std::fs;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------- SHA-256 ----------------
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e;
            e = d.wrapping_add(t1);
            d = c; c = b; b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e); h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g); h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..32].copy_from_slice(&sha256(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 { ipad[i] ^= k[i]; opad[i] ^= k[i]; }
    let mut inner = ipad.to_vec();
    inner.extend_from_slice(msg);
    let ih = sha256(&inner);
    let mut outer = opad.to_vec();
    outer.extend_from_slice(&ih);
    sha256(&outer)
}

const ITER: u32 = 60_000;

/// 비밀번호를 그대로 저장하지 않고 PBKDF2-HMAC-SHA256 으로 늘려서 저장합니다.
fn derive(password: &str, salt: &str) -> String {
    let mut block = salt.as_bytes().to_vec();
    block.extend_from_slice(&1u32.to_be_bytes());
    let mut u = hmac_sha256(password.as_bytes(), &block);
    let mut acc = u;
    for _ in 1..ITER {
        u = hmac_sha256(password.as_bytes(), &u);
        for i in 0..32 { acc[i] ^= u[i]; }
    }
    hex(&acc)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

fn rand_hex() -> String {
    // 시간 + 주소값 + 카운터를 섞어 해시 → 예측하기 어려운 값
    use std::sync::atomic::{AtomicU64, Ordering};
    static C: AtomicU64 = AtomicU64::new(0);
    let n = C.fetch_add(1, Ordering::SeqCst);
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let p = &C as *const _ as usize as u64;
    hex(&sha256(format!("{t}-{n}-{p}").as_bytes()))
}

// ---------------- 회원 ----------------
#[derive(Clone, PartialEq)]
pub enum Role { Admin, Member }

#[derive(Clone, PartialEq)]
pub enum Status { Pending, Active, Rejected }

#[derive(Clone)]
pub struct User {
    pub id: String,
    pub name: String,
    pub salt: String,
    pub hash: String,
    pub role: Role,
    pub status: Status,
    pub joined: u64,
}

impl User {
    pub fn is_admin(&self) -> bool { self.role == Role::Admin }
    /// 이름 앞부분의 기수 숫자 ("36기 정이안" → "36"). 예전 "1315 정이안" 형식이면 빈 값.
    pub fn sno(&self) -> String {
        match self.name.split_once(' ') {
            Some((a, _)) => match a.strip_suffix('기') {
                Some(n) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => n.to_string(),
                _ => String::new(),
            },
            None => String::new(),
        }
    }
    pub fn sname(&self) -> String {
        match self.name.split_once(' ') {
            Some((a, b)) if !a.is_empty() && a.trim_end_matches('기').chars().all(|c| c.is_ascii_digit()) => b.to_string(),
            _ => self.name.clone(),
        }
    }
    pub fn role_label(&self) -> &'static str { if self.is_admin() { "관리자" } else { "일반 회원" } }
    pub fn status_label(&self) -> &'static str {
        match self.status { Status::Pending => "승인 대기", Status::Active => "승인됨", Status::Rejected => "거절됨" }
    }
}

pub struct Store {
    pub users: Vec<User>,
    pub sessions: HashMap<String, String>, // 토큰 -> 아이디
}

const DB: &str = "users.txt";

fn store() -> &'static Mutex<Store> {
    static S: OnceLock<Mutex<Store>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(load()))
}

fn load() -> Store {
    let mut users = Vec::new();
    if let Ok(text) = fs::read_to_string(DB) {
        for line in text.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() < 7 { continue; }
            users.push(User {
                id: p[0].to_string(),
                name: p[1].to_string(),
                salt: p[2].to_string(),
                hash: p[3].to_string(),
                role: if p[4] == "admin" { Role::Admin } else { Role::Member },
                status: match p[5] { "active" => Status::Active, "rejected" => Status::Rejected, _ => Status::Pending },
                joined: p[6].parse().unwrap_or(0),
            });
        }
    }
    // 최초 실행이면 관리자 계정을 만들어 둡니다.
    if !users.iter().any(|u| u.id == "licona2010") {
        let salt = rand_hex();
        let hash = derive("Han!astro2010kasiNSH", &salt);
        users.push(User {
            id: "licona2010".into(), name: "36기 정이안".into(), salt, hash,
            role: Role::Admin, status: Status::Active, joined: now(),
        });
    }
    for u in users.iter_mut() {
        if u.id == "licona2010" && (u.name == "관리자" || u.name == "1315 정이안") { u.name = "36기 정이안".into(); }
    }
    let s = Store { users, sessions: HashMap::new() };
    save_users(&s.users);
    s
}

fn save_users(users: &[User]) {
    let text: String = users.iter().map(|u| format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        u.id, u.name, u.salt, u.hash,
        if u.is_admin() { "admin" } else { "member" },
        match u.status { Status::Active => "active", Status::Rejected => "rejected", _ => "pending" },
        u.joined
    )).collect();
    let _ = fs::write(DB, text);
}

pub fn init() { drop(store().lock()); }

pub fn user_of_token(token: &str) -> Option<User> {
    let s = store().lock().ok()?;
    let id = s.sessions.get(token)?.clone();
    s.users.iter().find(|u| u.id == id && u.status == Status::Active).cloned()
}

pub enum LoginResult { Ok(String), BadCredential, Pending, Rejected }

pub fn login(id: &str, pw: &str) -> LoginResult {
    let mut s = match store().lock() { Ok(v) => v, Err(_) => return LoginResult::BadCredential };
    let Some(u) = s.users.iter().find(|u| u.id == id).cloned() else { return LoginResult::BadCredential };
    if derive(pw, &u.salt) != u.hash { return LoginResult::BadCredential; }
    match u.status {
        Status::Pending => LoginResult::Pending,
        Status::Rejected => LoginResult::Rejected,
        Status::Active => {
            let t = rand_hex();
            s.sessions.insert(t.clone(), u.id.clone());
            LoginResult::Ok(t)
        }
    }
}

pub fn logout(token: &str) {
    if let Ok(mut s) = store().lock() { s.sessions.remove(token); }
}

pub fn signup(id: &str, name: &str, pw: &str) -> Result<(), &'static str> {
    let id = id.trim();
    let name = name.trim();
    if id.len() < 4 || id.len() > 20 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("아이디는 영문·숫자·밑줄 4~20자로 입력해 주세요.");
    }
    if name.is_empty() { return Err("이름을 입력해 주세요."); }
    if pw.chars().count() < 8 { return Err("비밀번호는 8자 이상으로 입력해 주세요."); }
    let mut s = store().lock().map_err(|_| "잠시 후 다시 시도해 주세요.")?;
    if s.users.iter().any(|u| u.id == id) { return Err("이미 있는 아이디예요."); }
    let salt = rand_hex();
    let hash = derive(pw, &salt);
    s.users.push(User {
        id: id.into(), name: name.into(), salt, hash,
        role: Role::Member, status: Status::Pending, joined: now(),
    });
    save_users(&s.users);
    let admins: Vec<String> = s.users.iter().filter(|u| u.is_admin() && u.status == Status::Active).map(|u| u.id.clone()).collect();
    for a in admins {
        send_mail(&a, "signup", id, &format!("{} ({}) 님이 회원가입을 신청했어요.", name, id));
    }
    Ok(())
}

pub fn list_users() -> Vec<User> {
    store().lock().map(|s| s.users.clone()).unwrap_or_default()
}

/// 관리자만 호출합니다. action: approve | reject | promote | demote | delete
pub fn admin_action(actor: &User, target_id: &str, action: &str) -> Result<String, String> {
    if !actor.is_admin() { return Err("관리자만 할 수 있어요.".into()); }
    let mut s = store().lock().map_err(|_| "잠시 후 다시 시도해 주세요.".to_string())?;
    if actor.id == target_id && matches!(action, "demote" | "delete" | "reject") {
        return Err("자기 자신에게는 할 수 없어요.".into());
    }
    let Some(i) = s.users.iter().position(|u| u.id == target_id) else { return Err("그런 회원이 없어요.".into()) };
    let msg = match action {
        "approve" => { s.users[i].status = Status::Active; format!("{} 님을 승인했어요.", target_id) }
        "reject" => { s.users[i].status = Status::Rejected; format!("{} 님의 신청을 거절했어요.", target_id) }
        "promote" => { s.users[i].role = Role::Admin; s.users[i].status = Status::Active; format!("{} 님을 관리자로 임명했어요.", target_id) }
        "demote" => { s.users[i].role = Role::Member; format!("{} 님을 일반 회원으로 바꿨어요.", target_id) }
        "delete" => { let u = s.users.remove(i); let id = u.id.clone();
            s.sessions.retain(|_, v| v != &id); format!("{} 님을 삭제했어요.", id) }
        _ => return Err("알 수 없는 요청이에요.".into()),
    };
    // 관리자가 한 명도 없어지지 않도록
    if !s.users.iter().any(|u| u.is_admin() && u.status == Status::Active) {
        return Err("마지막 관리자는 바꿀 수 없어요.".into());
    }
    save_users(&s.users);
    match action {
        "approve" => send_mail(target_id, "info", "", "회원가입이 승인되었어요. 환영합니다!"),
        "promote" => send_mail(target_id, "info", "", "관리자로 임명되었어요."),
        "demote" => send_mail(target_id, "info", "", "일반 회원으로 변경되었어요."),
        _ => {}
    }
    Ok(msg)
}

pub fn change_password(id: &str, old: &str, new: &str) -> Result<(), String> {
    if new.chars().count() < 8 { return Err("새 비밀번호는 8자 이상이어야 해요.".into()); }
    let mut s = store().lock().map_err(|_| "잠시 후 다시 시도해 주세요.".to_string())?;
    let Some(i) = s.users.iter().position(|u| u.id == id) else { return Err("회원을 찾지 못했어요.".into()) };
    if derive(old, &s.users[i].salt) != s.users[i].hash { return Err("지금 비밀번호가 맞지 않아요.".into()); }
    let salt = rand_hex();
    s.users[i].hash = derive(new, &salt);
    s.users[i].salt = salt;
    save_users(&s.users);
    Ok(())
}


// ---------------- 이름 변경 ----------------
pub fn make_name(sno: &str, sname: &str) -> Result<String, &'static str> {
    let sno = sno.trim();
    let sname = sname.trim().replace(['\t', '\n', '\r'], " ");
    let sno = sno.trim_end_matches('기').trim();
    if sno.is_empty() || sno.len() > 3 || !sno.chars().all(|c| c.is_ascii_digit()) || sno.parse::<u32>().unwrap_or(0) == 0 {
        return Err("기수는 숫자로 입력해 주세요. (예: 36)");
    }
    if sname.is_empty() || sname.chars().count() > 20 { return Err("이름을 1~20자로 입력해 주세요."); }
    Ok(format!("{}기 {}", sno.trim_start_matches('0'), sname))
}

pub fn rename(id: &str, name: &str) -> Result<(), String> {
    let mut s = store().lock().map_err(|_| "잠시 후 다시 시도해 주세요.".to_string())?;
    let Some(i) = s.users.iter().position(|u| u.id == id) else { return Err("회원을 찾지 못했어요.".into()) };
    s.users[i].name = name.to_string();
    save_users(&s.users);
    Ok(())
}

pub fn now_secs() -> u64 { now() }

/// 한국 시간 "YYYY-MM-DD HH:MM"
pub fn fmt_time(t: u64) -> String {
    let t = t as i64 + 9 * 3600;
    let days = t.div_euclid(86400);
    let sod = t.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02} {:02}:{:02}", y, m, d, sod / 3600, (sod % 3600) / 60)
}

// ---------------- 알림함 ----------------
#[derive(Clone)]
pub struct Mail {
    pub id: u64,
    pub to: String,
    pub kind: String,   // signup | info
    pub refid: String,  // signup이면 신청한 아이디
    pub text: String,
    pub time: u64,
    pub actionable: bool,
}

impl Mail {
    pub fn when(&self) -> String { fmt_time(self.time) }
}

const MAIL_DB: &str = "mail.txt";

fn mailbox() -> &'static Mutex<Vec<Mail>> {
    static M: OnceLock<Mutex<Vec<Mail>>> = OnceLock::new();
    M.get_or_init(|| {
        let mut v = Vec::new();
        if let Ok(text) = fs::read_to_string(MAIL_DB) {
            for line in text.lines() {
                let p: Vec<&str> = line.split('\t').collect();
                if p.len() < 6 { continue; }
                v.push(Mail {
                    id: p[0].parse().unwrap_or(0), to: p[1].into(), kind: p[2].into(),
                    refid: p[3].into(), text: p[4].into(), time: p[5].parse().unwrap_or(0),
                    actionable: false,
                });
            }
        }
        Mutex::new(v)
    })
}

fn save_mail(v: &[Mail]) {
    let text: String = v.iter().map(|m| format!("{}\t{}\t{}\t{}\t{}\t{}\n",
        m.id, m.to, m.kind, m.refid, m.text.replace(['\t', '\n', '\r'], " "), m.time)).collect();
    let _ = fs::write(MAIL_DB, text);
}

pub fn send_mail(to: &str, kind: &str, refid: &str, text: &str) {
    if let Ok(mut v) = mailbox().lock() {
        let id = v.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        v.push(Mail { id, to: to.into(), kind: kind.into(), refid: refid.into(), text: text.into(), time: now(), actionable: false });
        save_mail(&v);
    }
}

pub fn mails_for(id: &str) -> Vec<Mail> {
    let mut list: Vec<Mail> = match mailbox().lock() {
        Ok(v) => v.iter().filter(|m| m.to == id).cloned().collect(),
        Err(_) => Vec::new(),
    };
    let pending: Vec<String> = store().lock()
        .map(|s| s.users.iter().filter(|u| u.status == Status::Pending).map(|u| u.id.clone()).collect())
        .unwrap_or_default();
    for m in list.iter_mut() {
        m.actionable = m.kind == "signup" && pending.contains(&m.refid);
    }
    list.reverse();
    list
}

pub fn get_mail(owner: &str, mid: u64) -> Option<Mail> {
    mailbox().lock().ok()?.iter().find(|m| m.id == mid && m.to == owner).cloned()
}

pub fn delete_mail(owner: &str, mid: u64) {
    if let Ok(mut v) = mailbox().lock() {
        v.retain(|m| !(m.id == mid && m.to == owner));
        save_mail(&v);
    }
}

pub fn is_admin_id(id: &str) -> bool {
    store().lock().map(|s| s.users.iter().any(|u| u.id == id && u.is_admin())).unwrap_or(false)
}
