mod auth;
mod board;

use askama::Template;
use axum::{
    extract::Path,
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
    Form, Router,
};
use auth::User;
use serde::Deserialize;

use tower_http::services::ServeDir;

// ---------- 데이터 (여기만 고치면 내용이 바뀝니다) ----------
struct Term {
    year: &'static str,
    boss: &'static str, // 부장
    vice: &'static str, // 차장
}

const ALTAIR: &[Term] = &[
    Term { year: "2026", boss: "35기 정재영", vice: "35기 황재영" },
];
const BYEOLBEOT: &[Term] = &[
    Term { year: "2026", boss: "35기 황재영", vice: "35기 정재영" },
    Term { year: "2025", boss: "34기 이용후", vice: "34기 손지윤" },
    Term { year: "2024", boss: "33기 박병민", vice: "33기 장서희" },
    Term { year: "2023", boss: "32기 이학진", vice: "32기 김성은" },
];

struct Spec {
    k: &'static str,
    v: &'static str,
}

struct Equipment {
    id: &'static str,
    name: &'static str,
    kind: &'static str,
    brief: &'static str,
    photos: &'static [&'static str],
    specs: &'static [Spec],
    related_label: &'static str,
    related: &'static [(&'static str, &'static str)],
    features: &'static [&'static str],
}

struct Group {
    title: &'static str,
    items: &'static [&'static Equipment],
}

const TOA150B: Equipment = Equipment {
    id: "toa150b",
    name: "TAKAHASHI TOA-150B",
    kind: "굴절 망원경",
    brief: "150 mm · f/7.3",
    photos: &["/static/img/toa150b-1.jpg"],
    specs: &[
        Spec { k: "구경", v: "6인치 (150 mm)" },
        Spec { k: "초점거리", v: "1100 mm" },
        Spec { k: "초점비", v: "f/7.3" },
    ],
    related_label: "체결 가대",
    related: &[("rst300", "Rainbow Astro RST-300"), ],
    features: &[
        "아포크로매틱(apochromatic) 렌즈 구성으로 색수차가 최소화되어 있다.",
        "중간 정도의 초점거리를 가지고 있어 거의 모든 천체 대상에 적합하다.",
        "6인치의 대구경으로 높은 집광력을 가진다.",
        "초점비가 작은 편에 속하기 때문에 상이 밝다는 장점이 있다.",
    ],
};
const METASPACE: Equipment = Equipment {
    id: "metaspace",
    name: "메타스페이스 뉴턴 망원경",
    kind: "뉴턴 망원경",
    brief: "200 mm · f/4",
    photos: &["/static/img/metaspace-1.jpg"],
    specs: &[
        Spec { k: "구경", v: "8인치 (200 mm)" },
        Spec { k: "초점거리", v: "800 mm" },
        Spec { k: "초점비", v: "f/4" },
    ],
    related_label: "체결 가대",
    related: &[("rst300", "Rainbow Astro RST-300"), ],
    features: &[
        "작은 초점거리를 가지고 있어 큰 시직경을 가진 천체 대상에 적합하다.",
        "8인치의 대구경으로 높은 집광력을 가진다.",
        "초점비가 매우 작은 편에 속하기 때문에 상이 매우 밝다는 장점이 있다.",
    ],
};
const LUNT152: Equipment = Equipment {
    id: "lunt152",
    name: "Lunt 152mm Doppler True",
    kind: "태양 망원경",
    brief: "152 mm · f/6",
    photos: &["/static/img/lunt152-1.jpg"],
    specs: &[
        Spec { k: "구경", v: "6인치 (152 mm)" },
        Spec { k: "초점거리", v: "900 mm" },
        Spec { k: "초점비", v: "f/6" },
    ],
    related_label: "체결 가대",
    related: &[("rst300", "Rainbow Astro RST-300"), ],
    features: &[
        "압력 조절 에탈론(pressure tuned etalon) H-alpha 필터를 탑재했다.",
        "압력에 따라 투과 파장대역을 조절할 수 있다.",
        "전북과학고의 유일한 태양 망원경이다.",
    ],
};
const CDK125: Equipment = Equipment {
    id: "cdk125",
    name: "PlaneWave CDK12.5",
    kind: "CDK식 반사망원경",
    brief: "318 mm · f/8",
    photos: &["/static/img/cdk125-1.jpg"],
    specs: &[
        Spec { k: "구경", v: "12.5인치 (318 mm)" },
        Spec { k: "초점거리", v: "2541 mm" },
        Spec { k: "초점비", v: "f/8" },
    ],
    related_label: "체결 가대",
    related: &[("rst300", "Rainbow Astro RST-300"), ],
    features: &[
        "큰 초점거리를 가지고 있어 작은 시직경을 가진 천체 대상에 적합하다.",
        "12.5인치의 대구경으로 높은 집광력을 가진다.",
        "초점비가 높은 편에 속하기 때문에 상이 어둡다는 단점이 있다.",
    ],
};
const CDK17: Equipment = Equipment {
    id: "cdk17",
    name: "PlaneWave CDK17",
    kind: "CDK식 반사망원경",
    brief: "432 mm · f/6.8",
    photos: &["/static/img/cdk17-1.jpg"],
    specs: &[
        Spec { k: "구경", v: "17인치 (432 mm)" },
        Spec { k: "초점거리", v: "2939 mm" },
        Spec { k: "초점비", v: "f/6.8" },
    ],
    related_label: "체결 가대",
    related: &[("paramount", "Paramount ME II"), ],
    features: &[
        "모든 광학적 수차가 최소화되어 있다.",
        "큰 초점거리를 가지고 있어 작은 시직경을 가진 천체 대상에 적합하다.",
        "17인치의 대구경으로 매우 높은 집광력을 가진다.",
        "초점비가 작은 편에 속하기 때문에 상이 밝다는 장점이 있다.",
    ],
};
const RST300: Equipment = Equipment {
    id: "rst300",
    name: "Rainbow Astro RST-300",
    kind: "적도의",
    brief: "하모닉기어 · 30 kg",
    photos: &["/static/img/rst300-1.jpg", "/static/img/rst300-2.jpg"],
    specs: &[
        Spec { k: "사용 기어", v: "하모닉기어 (파동기어)" },
        Spec { k: "탑재중량", v: "30 kg (최대 50 kg)" },
    ],
    related_label: "체결 경통",
    related: &[("cdk125", "PlaneWave CDK12.5"), ("toa150b", "TAKAHASHI TOA-150B"), ("lunt152", "Lunt 152mm Doppler True 태양 망원경"), ("metaspace", "메타스페이스 뉴턴 망원경"), ],
    features: &[
        "탑재중량 30 kg까지 무게추가 필요하지 않다.",
        "밸런스에 둔감하기 때문에 카메라나 가이드스코프 같은 액세서리를 변경하여도 밸런스를 다시 맞출 필요가 없다.",
        "적경축에 브레이크 시스템이 내장되어 있어 백드라이브 현상을 방지한다.",
        "와이파이를 내장하고 있다.",
        "스마트폰의 SkySafari 앱을 통해 마운트를 제어할 수 있다.",
        "Ascom Driver도 USB뿐만 아니라 WiFi로 연결할 수 있다.",
        "GPS 수신기가 내장되어 있다.",
        "기계적인 원점을 찾기 위한 홈 센서가 내장되어 있다.",
        "Made In Korea",
    ],
};
const PARAMOUNT: Equipment = Equipment {
    id: "paramount",
    name: "Paramount ME II",
    kind: "적도의",
    brief: "웜기어 · 109 kg",
    photos: &["/static/img/paramount-1.jpg", "/static/img/paramount-2.jpg"],
    specs: &[
        Spec { k: "사용 기어", v: "웜기어" },
        Spec { k: "탑재중량", v: "109 kg (최대 218 kg)" },
    ],
    related_label: "체결 경통",
    related: &[("cdk17", "PlaneWave CDK17"), ],
    features: &[
        "The Sky X와 연동 시, TPoint 모델로 정교한 추적이 가능하다.",
        "The Sky X와 연동 시, PEC 학습을 통해 주기오차를 보정할 수 있다.",
        "MKS 5000 메인보드를 탑재했다. (굉장히 약하고 민감한 보드로 유명하다)",
    ],
};

const EM200: Equipment = Equipment {
    id: "em200",
    name: "Takahashi EM-200 Temma 2M",
    kind: "적도의",
    brief: "웜기어 · 16.5 kg · 보관중",
    photos: &["/static/img/em200-1.jpg"],
    specs: &[
        Spec { k: "사용 기어", v: "웜기어" },
        Spec { k: "탑재중량", v: "16.5 kg (최대 26.5 kg)" },
    ],
    related_label: "체결 경통",
    related: &[],
    features: &[
        "탑재중량 16.5 kg까지 무게추가 필요하지 않다.",
        "현재 사용하지 않는 가대이다.",
        "극축망원경이 내장되어 있다.",
        "구동 속도를 조절하는 기능이 존재한다.",
    ],
};

// 장비 페이지 분류: 원형 돔 경통 / 슬라이딩 돔 경통 / 가대
const GROUPS: &[Group] = &[
    Group { title: "원형 돔 경통", items: &[&CDK17] },
    Group { title: "슬라이딩 돔 경통", items: &[&TOA150B, &METASPACE, &LUNT152, &CDK125] },
    Group { title: "가대", items: &[&RST300, &PARAMOUNT, &EM200] },
];

fn find_equipment(id: &str) -> Option<&'static Equipment> {
    GROUPS.iter().flat_map(|g| g.items.iter().copied()).find(|e| e.id == id)
}

struct News {
    date: &'static str,
    title: &'static str,
}
const NEWS: &[News] = &[
    News { date: "2026-10-14", title: "천문대 홈페이지 제작 중" },
];


// ---------- 템플릿 ----------
#[derive(Template)]
#[template(path = "index.html")]
struct Index;

#[derive(Template)]
#[template(path = "about.html")]
struct About;

#[derive(Template)]
#[template(path = "history.html")]
struct History {
    altair: &'static [Term],
    byeolbeot: &'static [Term],
}

#[derive(Template)]
#[template(path = "usage.html")]
struct Usage;

#[derive(Template)]
#[template(path = "usage_sliding.html")]
struct UsageSliding;

#[derive(Template)]
#[template(path = "usage_round.html")]
struct UsageRound;

#[derive(Template)]
#[template(path = "info.html")]
struct Info;

#[derive(Template)]
#[template(path = "info_caniscope.html")]
struct InfoCanIScope;

#[derive(Template)]
#[template(path = "equipment.html")]
struct EquipmentList {
    groups: &'static [Group],
}

#[derive(Template)]
#[template(path = "equipment_detail.html")]
struct EquipmentDetail {
    e: &'static Equipment,
}

#[derive(Template)]
#[template(path = "remote.html")]
struct Remote {
    scopes: Vec<&'static str>,
    active: Vec<Session>,
    past: Vec<Session>,
    msg: String,
    me_id: String,
    is_admin: bool,
    now: String,
}

// ===== 원격 관측: 망원경 사용 기록 (remote.txt) =====
const SCOPES: [&str; 5] = ["PlaneWave CDK12.5", "TAKAHASHI TOA-150B", "Lunt 152mm", "메타스페이스 뉴턴", "PlaneWave CDK17"];
#[derive(Clone)]
struct Session { id: u64, scope: String, user: String, user_name: String, start: String, end: String }
fn rm_load() -> Vec<Session> {
    std::fs::read_to_string("remote.txt").unwrap_or_default().lines().filter_map(|l| {
        let p: Vec<&str> = l.split('\t').collect();
        if p.len() < 6 { return None; }
        Some(Session { id: p[0].parse().ok()?, scope: p[1].into(), user: p[2].into(), user_name: p[3].into(), start: p[4].into(), end: p[5].into() })
    }).collect()
}
fn rm_save(v: &[Session]) {
    let t: String = v.iter().map(|x| format!("{}\t{}\t{}\t{}\t{}\t{}\n", x.id, x.scope, x.user, x.user_name, x.start, x.end)).collect();
    let _ = std::fs::write("remote.txt", t);
}
fn rm_lock() -> &'static std::sync::Mutex<()> {
    static L: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    L.get_or_init(|| std::sync::Mutex::new(()))
}
fn now_min() -> String { let t = auth::fmt_time(auth::now_secs()); t.chars().take(16).collect() }
fn remote_page(u: &auth::User, msg: String) -> Html<String> {
    let all = rm_load();
    let active: Vec<Session> = all.iter().filter(|x| x.end.is_empty()).cloned().collect();
    let past: Vec<Session> = all.iter().rev().filter(|x| !x.end.is_empty()).take(20).cloned().collect();
    page(Remote { scopes: SCOPES.to_vec(), active, past, msg, me_id: u.id.clone(), is_admin: u.is_admin(), now: now_min().replace(' ', "T") })
}

#[derive(Template)]
#[template(path = "news.html")]
struct NewsPage {
    items: &'static [News],
}

fn page<T: Template>(t: T) -> Html<String> {
    Html(t.render().unwrap_or_else(|e| format!("template error: {e}")))
}

async fn index() -> Html<String> { page(Index) }
async fn about() -> Html<String> { page(About) }
async fn history() -> Html<String> {
    page(History { altair: ALTAIR, byeolbeot: BYEOLBEOT })
}
async fn usage() -> Html<String> { page(Usage) }
async fn usage_sliding() -> Html<String> { page(UsageSliding) }
async fn usage_round() -> Html<String> { page(UsageRound) }
async fn info() -> Html<String> { page(Info) }
async fn info_caniscope() -> Html<String> { page(InfoCanIScope) }
const ETC_GROUPS: [&str; 3] = ["천문과 직접적으로 관련있음", "천문과 간접적으로 관련있음", "천문과 관련없음"];
pub struct Etc { pub n: usize, pub name: &'static str, pub desc: &'static str, pub g: usize }
const ETC: &[Etc] = &[
    Etc { n: 1, name: "Vixen SD115S", desc: "이동식 굴절망원경, 2대 있음. 1대는 대물렌즈가 파손됐고(1994년 취득), 1대는 온전함(2007년 취득). 보관함에 보관 중.", g: 0 },
    Etc { n: 2, name: "Lunt 60mm Doppler True", desc: "이동식 태양망원경. 함께 있는 접안렌즈는 PENTAX 30mm.", g: 0 },
    Etc { n: 3, name: "ArcTracker 구동 컨트롤러", desc: "이동식 망원경용 추적 구동 컨트롤러. 천체사진 촬영용.", g: 0 },
    Etc { n: 4, name: "Vixen SPHINX GP102M-SM", desc: "반사망원경용 적도의 가대 (+ 삼각대).", g: 0 },
    Etc { n: 5, name: "PlaneWave USB", desc: "PlaneWave 제품 설명서와 구동 프로그램(.exe)이 들어 있음. 일부는 36기가 따로 보관 중.", g: 0 },
    Etc { n: 6, name: "SMC PENTAX XW-7", desc: "초점거리 7mm 접안렌즈.", g: 0 },
    Etc { n: 7, name: "Vixen VC200L", desc: "VISAC식 반사굴절망원경. 과거 자주 쓰던 이동식 망원경으로, 현재 보관 중.", g: 0 },
    Etc { n: 8, name: "Starlight Feather Touch Focuser", desc: "Vixen VC200L용 수동 포커서.", g: 0 },
    Etc { n: 9, name: "HOYA HMC UV(C) 82mm 필터", desc: "과거에 사용하던 UV 필터.", g: 0 },
    Etc { n: 10, name: "49mm 크로스 필터", desc: "밝은 점광원이 십자 모양으로 뻗어 보이게 하는 촬영용 필터.", g: 0 },
    Etc { n: 11, name: "과거 망원경 필터", desc: "20~30년 전 별벗이 쓰던 필터. 사용법과 맞는 망원경은 알 수 없음. 이동식 망원경용 문필터나 태양필터로 추측.", g: 0 },
    Etc { n: 12, name: "Starlight Xpress MX5-C", desc: "오래전에 사용하던 12bit CCD.", g: 0 },
    Etc { n: 13, name: "건전지", desc: "AAA 망간, AAA 알카라인, AA 알카라인 배터리 다수.", g: 1 },
    Etc { n: 14, name: "핫팩", desc: "천문부의 겨울 필수품. 36기 심지수 님이 사비로 구입.", g: 1 },
    Etc { n: 15, name: "과거 CD", desc: "컴퓨터·망원경 컨트롤러 관련 자료가 든 CD.", g: 1 },
    Etc { n: 16, name: "Petzl e+LITE", desc: "헤드라이트.", g: 2 },
    Etc { n: 17, name: "SATO SK-8700 Ⅱ", desc: "비접촉 적외선 온도계. 원래 물리부 소유.", g: 2 },
    Etc { n: 18, name: "SMART SENSOR AR300+", desc: "비접촉 적외선 온도계 (NO. 01869821). 원래 물리부 소유.", g: 2 },
];

#[derive(Template)]
#[template(path = "etc.html")]
struct EtcList { groups: Vec<(&'static str, Vec<&'static Etc>)> }

#[derive(Template)]
#[template(path = "etc_detail.html")]
struct EtcDetail { e: &'static Etc, group: &'static str, prev: Option<&'static Etc>, next: Option<&'static Etc> }

async fn etc_list() -> Html<String> {
    let groups = ETC_GROUPS.iter().enumerate()
        .map(|(i, t)| (*t, ETC.iter().filter(|e| e.g == i).collect())).collect();
    page(EtcList { groups })
}
async fn etc_detail(Path(n): Path<usize>) -> Result<Html<String>, StatusCode> {
    let Some(i) = ETC.iter().position(|e| e.n == n) else { return Err(StatusCode::NOT_FOUND) };
    let e = &ETC[i];
    let prev = if i > 0 { ETC.get(i - 1) } else { None };
    Ok(page(EtcDetail { e, group: ETC_GROUPS[e.g], prev, next: ETC.get(i + 1) }))
}

async fn equipment() -> Html<String> { page(EquipmentList { groups: GROUPS }) }
async fn equipment_detail(Path(id): Path<String>) -> Result<Html<String>, StatusCode> {
    match find_equipment(&id) {
        Some(e) => Ok(page(EquipmentDetail { e })),
        None => Err(StatusCode::NOT_FOUND),
    }
}
async fn remote(h: HeaderMap) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    remote_page(&u, String::new()).into_response()
}
async fn news() -> Html<String> { page(NewsPage { items: NEWS }) }

#[derive(Deserialize)]
struct RemoteForm { scope: String, start: String }

async fn remote_submit(h: HeaderMap, Form(f): Form<RemoteForm>) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    let scope = f.scope.trim().to_string();
    let start = f.start.trim().replace('T', " ").chars().take(16).collect::<String>();
    if !SCOPES.contains(&scope.as_str()) { return remote_page(&u, "망원경을 골라 주세요.".into()).into_response(); }
    if start.len() != 16 || start.contains('\t') { return remote_page(&u, "사용 시작 시간을 입력해 주세요.".into()).into_response(); }
    let _g = rm_lock().lock();
    let mut all = rm_load();
    if let Some(x) = all.iter().find(|x| x.end.is_empty() && x.scope == scope) {
        let m = format!("{}은(는) 지금 {}님이 사용 중이에요.", scope, x.user_name);
        return remote_page(&u, m).into_response();
    }
    let id = all.iter().map(|x| x.id).max().unwrap_or(0) + 1;
    all.push(Session { id, scope, user: u.id.clone(), user_name: u.name.replace('\t', " "), start, end: String::new() });
    rm_save(&all);
    Redirect::to("/remote").into_response()
}

async fn remote_end(Path(id): Path<u64>, h: HeaderMap) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    let _g = rm_lock().lock();
    let mut all = rm_load();
    if let Some(x) = all.iter_mut().find(|x| x.id == id && x.end.is_empty()) {
        if x.user == u.id || u.is_admin() { x.end = now_min(); rm_save(&all); }
    }
    Redirect::to("/remote").into_response()
}


// ---------- 로그인 ----------
#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage { msg: String, me: Option<User> }

#[derive(Template)]
#[template(path = "signup.html")]
struct SignupPage { msg: String, done: bool, me: Option<User> }

#[derive(Template)]
#[template(path = "account.html")]
struct AccountPage { msg: String, me: Option<User>, mails: Vec<auth::Mail> }

#[derive(Template)]
#[template(path = "admin.html")]
struct AdminPage { msg: String, users: Vec<User>, me: Option<User>, public: bool }

fn token_of(h: &HeaderMap) -> String {
    h.get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|c| c.split(';').map(|x| x.trim()).find_map(|x| x.strip_prefix("sid=")))
        .unwrap_or("")
        .to_string()
}
fn me_of(h: &HeaderMap) -> Option<User> { auth::user_of_token(&token_of(h)) }

#[derive(Deserialize)]
struct LoginForm { id: String, pw: String }
#[derive(Deserialize)]
struct SignupForm { id: String, sno: String, sname: String, pw: String, pw2: String }
#[derive(Deserialize)]
struct AdminForm { target: String, action: String }
#[derive(Deserialize)]
struct PwForm { old: String, new1: String, new2: String }

async fn login_get(h: HeaderMap) -> Response {
    match me_of(&h) {
        Some(_) => Redirect::to("/account").into_response(),
        None => {
            let mut out = HeaderMap::new();
            out.append(header::SET_COOKIE, "li=; Path=/; Max-Age=0".parse().unwrap());
            (out, page(LoginPage { msg: String::new(), me: None })).into_response()
        }
    }
}
async fn login_post(Form(f): Form<LoginForm>) -> Response {
    match auth::login(f.id.trim(), &f.pw) {
        auth::LoginResult::Ok(token) => {
            let mut h = HeaderMap::new();
            h.append(
                header::SET_COOKIE,
                format!("sid={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=86400").parse().unwrap(),
            );
            h.append(header::SET_COOKIE, "li=1; Path=/; SameSite=Lax; Max-Age=86400".parse().unwrap());
            (h, Redirect::to("/account")).into_response()
        }
        auth::LoginResult::Pending => page(LoginPage { msg: "아직 관리자 승인을 기다리는 계정이에요.".into(), me: None }).into_response(),
        auth::LoginResult::Rejected => page(LoginPage { msg: "가입이 거절된 계정이에요. 관리자에게 문의해 주세요.".into(), me: None }).into_response(),
        auth::LoginResult::BadCredential => page(LoginPage { msg: "아이디 또는 비밀번호가 맞지 않아요.".into(), me: None }).into_response(),
    }
}
async fn logout(h: HeaderMap) -> Response {
    auth::logout(&token_of(&h));
    let mut out = HeaderMap::new();
    out.append(header::SET_COOKIE, "sid=; Path=/; HttpOnly; Max-Age=0".parse().unwrap());
    out.append(header::SET_COOKIE, "li=; Path=/; Max-Age=0".parse().unwrap());
    (out, Redirect::to("/")).into_response()
}
async fn signup_get(h: HeaderMap) -> Html<String> {
    page(SignupPage { msg: String::new(), done: false, me: me_of(&h) })
}
async fn signup_post(h: HeaderMap, Form(f): Form<SignupForm>) -> Html<String> {
    let me = me_of(&h);
    if f.pw != f.pw2 {
        return page(SignupPage { msg: "비밀번호 확인이 일치하지 않아요.".into(), done: false, me });
    }
    let name = match auth::make_name(&f.sno, &f.sname) {
        Ok(n) => n,
        Err(e) => return page(SignupPage { msg: e.to_string(), done: false, me }),
    };
    match auth::signup(&f.id, &name, &f.pw) {
        Ok(()) => page(SignupPage { msg: String::new(), done: true, me }),
        Err(e) => page(SignupPage { msg: e.to_string(), done: false, me }),
    }
}
async fn account_get(h: HeaderMap) -> Response {
    match me_of(&h) {
        None => Redirect::to("/login").into_response(),
        Some(u) => { let mails = auth::mails_for(&u.id); page(AccountPage { msg: String::new(), me: Some(u), mails }).into_response() }
    }
}
async fn account_post(h: HeaderMap, Form(f): Form<PwForm>) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    let msg = if f.new1 != f.new2 {
        "새 비밀번호 확인이 일치하지 않아요.".to_string()
    } else {
        match auth::change_password(&u.id, &f.old, &f.new1) {
            Ok(()) => "비밀번호를 바꿨어요.".to_string(),
            Err(e) => e,
        }
    };
    let mails = auth::mails_for(&u.id);
    page(AccountPage { msg, me: Some(u), mails }).into_response()
}

#[derive(Deserialize)]
struct NameForm { sno: String, sname: String }
async fn account_name(h: HeaderMap, Form(f): Form<NameForm>) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    let msg = match auth::make_name(&f.sno, &f.sname) {
        Ok(n) => match auth::rename(&u.id, &n) { Ok(()) => "이름을 바꿨어요.".to_string(), Err(e) => e },
        Err(e) => e.to_string(),
    };
    let u = me_of(&h).unwrap_or(u);
    let mails = auth::mails_for(&u.id);
    page(AccountPage { msg, me: Some(u), mails }).into_response()
}

#[derive(Deserialize)]
struct MailForm { mid: u64, action: String }
async fn mail_post(h: HeaderMap, Form(f): Form<MailForm>) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    let msg = match auth::get_mail(&u.id, f.mid) {
        None => "알림을 찾지 못했어요.".to_string(),
        Some(m) => match f.action.as_str() {
            "delete" => { auth::delete_mail(&u.id, m.id); "알림을 지웠어요.".to_string() }
            "approve" | "reject" if m.kind == "signup" => {
                match auth::admin_action(&u, &m.refid, &f.action) { Ok(x) => x, Err(e) => e }
            }
            _ => "알 수 없는 요청이에요.".to_string(),
        },
    };
    let mails = auth::mails_for(&u.id);
    page(AccountPage { msg, me: Some(u), mails }).into_response()
}

// ---------- 게시판 ----------
pub struct Tab { pub label: String, pub href: String, pub on: bool }
pub struct CatOpt { pub name: String, pub sel: bool }
fn cat_opts(cur: &str, is_admin: bool) -> Vec<CatOpt> {
    board::CATS.iter().filter(|c| is_admin || **c != "공지").map(|c| CatOpt { name: c.to_string(), sel: *c == cur }).collect()
}
pub struct PageLink { pub n: usize, pub href: String, pub on: bool }

#[derive(Template)]
#[template(path = "board.html")]
struct BoardPage {
    notices: Vec<board::Post>, posts: Vec<board::Post>, tabs: Vec<Tab>, pages: Vec<PageLink>,
    prev_href: String, next_href: String, total: usize, q: String, field: String, cat: String, best: bool,
}

#[derive(Template)]
#[template(path = "board_write.html")]
struct BoardWritePage { msg: String, cats: Vec<CatOpt>, is_admin: bool, edit_id: u64, cat: String, title: String, body: String }

#[derive(Template)]
#[template(path = "board_post.html")]
struct BoardPostPage {
    p: board::Post, comments: Vec<board::Comment>, can_del: bool, can_edit: bool, voted: bool,
    me_id: String, is_admin: bool, msg: String,
    prev: Option<board::Post>, next: Option<board::Post>,
}

#[derive(Deserialize, Default)]
struct BoardQuery {
    #[serde(default)] cat: String,
    #[serde(default)] best: String,
    #[serde(default)] q: String,
    #[serde(default)] field: String,
    #[serde(default)] page: String,
    #[serde(default)] msg: String,
}

fn enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { o.push(b as char) } else { o.push_str(&format!("%{:02X}", b)) }
    }
    o
}
fn board_href(cat: &str, best: bool, q: &str, field: &str, page: usize) -> String {
    let mut parts = Vec::new();
    if !cat.is_empty() { parts.push(format!("cat={}", enc(cat))); }
    if best { parts.push("best=1".into()); }
    if !q.is_empty() { parts.push(format!("q={}&field={}", enc(q), enc(field))); }
    if page > 1 { parts.push(format!("page={}", page)); }
    if parts.is_empty() { "/board".into() } else { format!("/board?{}", parts.join("&")) }
}

async fn board_list(axum::extract::Query(bq): axum::extract::Query<BoardQuery>) -> Html<String> {
    let best = bq.best == "1";
    let cat = if board::CATS.contains(&bq.cat.as_str()) { bq.cat.clone() } else { String::new() };
    let field = if ["title", "all", "author"].contains(&bq.field.as_str()) { bq.field.clone() } else { "title".to_string() };
    let page_n: usize = bq.page.parse().unwrap_or(1).max(1);
    let r = board::list(&cat, best, &bq.q, &field, page_n);
    let page_n = page_n.min(r.pages);

    let mut tabs = vec![
        Tab { label: "전체".into(), href: "/board".into(), on: cat.is_empty() && !best },
        Tab { label: "★ 개념글".into(), href: board_href("", true, "", "", 1), on: best },
    ];
    for c in board::CATS { tabs.push(Tab { label: c.to_string(), href: board_href(c, false, "", "", 1), on: cat == c }); }

    let start = if page_n > 5 { page_n - 4 } else { 1 };
    let end = (start + 9).min(r.pages);
    let pages = (start..=end).map(|n| PageLink { n, href: board_href(&cat, best, &bq.q, &field, n), on: n == page_n }).collect();
    let prev_href = if page_n > 1 { board_href(&cat, best, &bq.q, &field, page_n - 1) } else { String::new() };
    let next_href = if page_n < r.pages { board_href(&cat, best, &bq.q, &field, page_n + 1) } else { String::new() };

    page(BoardPage { notices: r.notices, posts: r.posts, tabs, pages, prev_href, next_href, total: r.total,
        q: bq.q.clone(), field, cat, best })
}

#[derive(Deserialize)]
struct PostForm { #[serde(default)] pin: String, title: String, body: String }
impl PostForm { fn cat(&self) -> String { if self.pin == "1" { "공지".into() } else { "일반".into() } } }

async fn board_write_get(h: HeaderMap) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    page(BoardWritePage { msg: String::new(), cats: cat_opts("일반", u.is_admin()), is_admin: u.is_admin(), edit_id: 0,
        cat: "일반".into(), title: String::new(), body: String::new() }).into_response()
}
async fn board_write(h: HeaderMap, Form(f): Form<PostForm>) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    match board::add(&u.id, &u.name, u.is_admin(), &f.cat(), &f.title, &f.body) {
        Ok(id) => Redirect::to(&format!("/board/{id}")).into_response(),
        Err(e) => page(BoardWritePage { msg: e.to_string(), cats: cat_opts(&f.cat(), u.is_admin()), is_admin: u.is_admin(), edit_id: 0,
            cat: f.cat(), title: f.title, body: f.body }).into_response(),
    }
}
async fn board_edit_get(Path(id): Path<u64>, h: HeaderMap) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    match board::get(id) {
        Some(p) if p.author == u.id => page(BoardWritePage { msg: String::new(), cats: cat_opts(&p.cat, u.is_admin()), is_admin: u.is_admin(),
            edit_id: id, cat: p.cat, title: p.title, body: p.body }).into_response(),
        _ => Redirect::to(&format!("/board/{id}")).into_response(),
    }
}
async fn board_edit(Path(id): Path<u64>, h: HeaderMap, Form(f): Form<PostForm>) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    match board::edit(id, &u.id, u.is_admin(), &f.cat(), &f.title, &f.body) {
        Ok(()) => Redirect::to(&format!("/board/{id}")).into_response(),
        Err(e) => page(BoardWritePage { msg: e.to_string(), cats: cat_opts(&f.cat(), u.is_admin()), is_admin: u.is_admin(),
            edit_id: id, cat: f.cat(), title: f.title, body: f.body }).into_response(),
    }
}
async fn board_view(Path(id): Path<u64>, axum::extract::Query(bq): axum::extract::Query<BoardQuery>, h: HeaderMap) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    match board::view(id, &u.id) {
        Some((p, comments, voted)) => {
            let can_del = u.is_admin() || p.author == u.id;
            let can_edit = p.author == u.id;
            let (prev, next) = board::neighbors(id);
            page(BoardPostPage { p, comments, can_del, can_edit, voted, me_id: u.id.clone(), is_admin: u.is_admin(),
                msg: bq.msg.clone(), prev, next }).into_response()
        }
        None => (StatusCode::NOT_FOUND, "글을 찾지 못했어요.").into_response(),
    }
}
async fn board_delete(Path(id): Path<u64>, h: HeaderMap) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    board::delete(id, &u.id, u.is_admin());
    Redirect::to("/board").into_response()
}
#[derive(Deserialize)]
struct VoteForm { dir: String }
async fn board_vote(Path(id): Path<u64>, h: HeaderMap, Form(f): Form<VoteForm>) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    match board::vote(id, &u.id, f.dir == "up") {
        Ok(()) => Redirect::to(&format!("/board/{id}")).into_response(),
        Err(e) => Redirect::to(&format!("/board/{id}?msg={}", enc(e))).into_response(),
    }
}
#[derive(Deserialize)]
struct CommentForm { body: String }
async fn board_comment(Path(id): Path<u64>, h: HeaderMap, Form(f): Form<CommentForm>) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    match board::add_comment(id, &u.id, &u.name, &f.body) {
        Ok(()) => Redirect::to(&format!("/board/{id}#comments")).into_response(),
        Err(e) => Redirect::to(&format!("/board/{id}?msg={}#comments", enc(e))).into_response(),
    }
}
async fn board_comment_delete(Path(cid): Path<u64>, h: HeaderMap) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    match board::delete_comment(cid, &u.id, u.is_admin()) {
        Some(pid) => Redirect::to(&format!("/board/{pid}#comments")).into_response(),
        None => Redirect::to("/board").into_response(),
    }
}

// ===== 공개 모드 (발표용) — public.txt 에 "1"이면 켜짐 =====
static PUBLIC: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn public_mode() -> bool { PUBLIC.load(std::sync::atomic::Ordering::Relaxed) }
fn set_public_mode(on: bool) {
    PUBLIC.store(on, std::sync::atomic::Ordering::Relaxed);
    let _ = std::fs::write("public.txt", if on { "1" } else { "0" });
}
fn load_public_mode() {
    let on = std::fs::read_to_string("public.txt").map(|s| s.trim() == "1").unwrap_or(false);
    PUBLIC.store(on, std::sync::atomic::Ordering::Relaxed);
}

// 로그인하지 않으면 공개 페이지 외에는 로그인 화면으로 보냅니다.
// 공개 모드에서는 보기 페이지는 모두 열리고, 글쓰기·원격 관측·내 계정·회원 관리는 여전히 로그인이 필요해요.
async fn gate(req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let pub_on = public_mode();
    let ok = {
        let p = req.uri().path();
        pub_on || p == "/" || p == "/login" || p == "/signup" || p == "/logout"
            || p.starts_with("/static/") || me_of(req.headers()).is_some()
    };
    let mut res = if ok { next.run(req).await } else { Redirect::to("/login").into_response() };
    let ck = if pub_on { "pm=1; Path=/; SameSite=Lax" } else { "pm=0; Path=/; Max-Age=0; SameSite=Lax" };
    if let Ok(v) = axum::http::HeaderValue::from_str(ck) { res.headers_mut().append(axum::http::header::SET_COOKIE, v); }
    res
}
async fn admin_get(h: HeaderMap) -> Response {
    match me_of(&h) {
        Some(u) if u.is_admin() => page(AdminPage { msg: String::new(), users: auth::list_users(), me: Some(u), public: public_mode() }).into_response(),
        Some(_) => (StatusCode::FORBIDDEN, page(LoginPage { msg: "관리자만 볼 수 있는 페이지예요.".into(), me: None })).into_response(),
        None => Redirect::to("/login").into_response(),
    }
}
async fn admin_post(h: HeaderMap, Form(f): Form<AdminForm>) -> Response {
    let Some(u) = me_of(&h) else { return Redirect::to("/login").into_response() };
    if !u.is_admin() { return (StatusCode::FORBIDDEN, "관리자만 할 수 있어요.").into_response(); }
    let msg = match f.action.trim() {
        "public_on" => { set_public_mode(true); "공개 모드를 켰어요. 이제 로그인하지 않아도 모든 페이지를 볼 수 있어요.".to_string() }
        "public_off" => { set_public_mode(false); "공개 모드를 껐어요. 다시 로그인해야 볼 수 있어요.".to_string() }
        a => match auth::admin_action(&u, f.target.trim(), a) { Ok(m) => m, Err(e) => e },
    };
    page(AdminPage { msg, users: auth::list_users(), me: Some(u), public: public_mode() }).into_response()
}

#[tokio::main]
async fn main() {
    auth::init();
    load_public_mode();
    let app = Router::new()
        .route("/", get(index))
        .route("/about", get(about))
        .route("/history", get(history))
        .route("/usage", get(usage))
        .route("/usage/sliding", get(usage_sliding))
        .route("/usage/round", get(usage_round))
        .route("/equipment", get(equipment))
        .route("/equipment/etc", get(etc_list))
        .route("/equipment/etc/:n", get(etc_detail))
        .route("/equipment/:id", get(equipment_detail))
        .route("/info", get(info))
        .route("/info/caniscope", get(info_caniscope))
        .route("/remote", get(remote).post(remote_submit))
        .route("/remote/:id/end", axum::routing::post(remote_end))
        .route("/news", get(|| async { Redirect::to("/board") }))
        .route("/board", get(board_list).post(board_write))
        .route("/board/write", get(board_write_get))
        .route("/board/:id", get(board_view))
        .route("/board/:id/edit", get(board_edit_get).post(board_edit))
        .route("/board/:id/delete", axum::routing::post(board_delete))
        .route("/board/:id/vote", axum::routing::post(board_vote))
        .route("/board/:id/comment", axum::routing::post(board_comment))
        .route("/comment/:cid/delete", axum::routing::post(board_comment_delete))
        .route("/account/name", axum::routing::post(account_name))
        .route("/mail", axum::routing::post(mail_post))
        .route("/login", get(login_get).post(login_post))
        .route("/logout", get(logout))
        .route("/signup", get(signup_get).post(signup_post))
        .route("/account", get(account_get).post(account_post))
        .route("/admin", get(admin_get).post(admin_post))
        .nest_service("/static", ServeDir::new("static"))
        .layer(axum::middleware::from_fn(gate));

    // 기본값 0.0.0.0:3000 → 같은 네트워크의 다른 컴퓨터도 접속 가능
    // 내 컴퓨터만 쓰려면 환경변수 BIND=127.0.0.1:3000
    let addr = std::env::var("BIND").unwrap_or_else(|_| "0.0.0.0:3000".to_string());
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("서버 실행 중: {addr}");
    println!("내 컴퓨터: http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
