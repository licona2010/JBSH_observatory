// 커뮤니티 게시판 (posts.txt · comments.txt · votes.txt)
use std::collections::HashSet;
use std::fs;
use std::sync::{Mutex, OnceLock};

pub const CATS: [&str; 2] = ["공지", "일반"];
pub const BEST_LINE: i64 = 3; // 추천-비추천이 이 이상이면 개념글
pub const PER_PAGE: usize = 20;

#[derive(Clone)]
pub struct Post {
    pub id: u64,
    pub author: String,
    pub author_name: String,
    pub time: u64,
    pub title: String,
    pub body: String,
    pub cat: String,
    pub views: u64,
    pub up: i64,
    pub down: i64,
    pub ncomments: usize,
    pub admin: bool,
}

impl Post {
    pub fn when(&self) -> String { crate::auth::fmt_time(self.time) }
    pub fn short_time(&self) -> String {
        let w = self.when();
        let today = crate::auth::fmt_time(crate::auth::now_secs());
        if w[..10] == today[..10] { w[11..].to_string() } else { w[5..10].replace('-', ".") }
    }
    pub fn is_best(&self) -> bool { self.up - self.down >= BEST_LINE }
    pub fn is_notice(&self) -> bool { self.cat == "공지" }
}

#[derive(Clone)]
pub struct Comment {
    pub id: u64,
    pub post: u64,
    pub author: String,
    pub author_name: String,
    pub time: u64,
    pub body: String,
}
impl Comment {
    pub fn when(&self) -> String { crate::auth::fmt_time(self.time) }
}

struct Db {
    posts: Vec<Post>,
    comments: Vec<Comment>,
    votes: HashSet<(u64, String)>, // (글, 아이디) — 한 사람 한 번
    viewed: HashSet<(u64, String)>,
}

const P_DB: &str = "posts.txt";
const C_DB: &str = "comments.txt";
const V_DB: &str = "votes.txt";

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\r', "").replace('\n', "\\n")
}
fn unesc(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn db() -> &'static Mutex<Db> {
    static D: OnceLock<Mutex<Db>> = OnceLock::new();
    D.get_or_init(|| {
        let mut posts = Vec::new();
        if let Ok(t) = fs::read_to_string(P_DB) {
            for line in t.lines() {
                let p: Vec<&str> = line.split('\t').collect();
                if p.len() < 6 { continue; }
                let num = |i: usize| p.get(i).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
                posts.push(Post {
                    id: p[0].parse().unwrap_or(0),
                    author: unesc(p[1]),
                    author_name: unesc(p[2]),
                    time: p[3].parse().unwrap_or(0),
                    title: unesc(p[4]),
                    body: unesc(p[5]),
                    cat: p.get(6).map(|x| unesc(x)).filter(|x| !x.is_empty()).unwrap_or_else(|| "일반".into()),
                    views: num(7).max(0) as u64,
                    up: num(8),
                    down: num(9),
                    ncomments: 0, admin: false,
                });
            }
        }
        let mut comments = Vec::new();
        if let Ok(t) = fs::read_to_string(C_DB) {
            for line in t.lines() {
                let p: Vec<&str> = line.split('\t').collect();
                if p.len() < 6 { continue; }
                comments.push(Comment {
                    id: p[0].parse().unwrap_or(0),
                    post: p[1].parse().unwrap_or(0),
                    author: unesc(p[2]),
                    author_name: unesc(p[3]),
                    time: p[4].parse().unwrap_or(0),
                    body: unesc(p[5]),
                });
            }
        }
        let mut votes = HashSet::new();
        if let Ok(t) = fs::read_to_string(V_DB) {
            for line in t.lines() {
                if let Some((a, b)) = line.split_once('\t') {
                    votes.insert((a.parse().unwrap_or(0), b.to_string()));
                }
            }
        }
        let mut d = Db { posts, comments, votes, viewed: HashSet::new() };
        recount(&mut d);
        Mutex::new(d)
    })
}

fn recount(d: &mut Db) {
    for p in d.posts.iter_mut() {
        p.ncomments = d.comments.iter().filter(|c| c.post == p.id).count();
    }
}

fn save_posts(d: &Db) {
    let t: String = d.posts.iter().map(|p| format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        p.id, esc(&p.author), esc(&p.author_name), p.time, esc(&p.title), esc(&p.body),
        esc(&p.cat), p.views, p.up, p.down)).collect();
    let _ = fs::write(P_DB, t);
}
fn save_comments(d: &Db) {
    let t: String = d.comments.iter().map(|c| format!("{}\t{}\t{}\t{}\t{}\t{}\n",
        c.id, c.post, esc(&c.author), esc(&c.author_name), c.time, esc(&c.body))).collect();
    let _ = fs::write(C_DB, t);
}
fn save_votes(d: &Db) {
    let t: String = d.votes.iter().map(|(p, u)| format!("{}\t{}\n", p, u)).collect();
    let _ = fs::write(V_DB, t);
}

pub struct ListResult {
    pub notices: Vec<Post>,
    pub posts: Vec<Post>,
    pub total: usize,
    pub pages: usize,
}

/// cat: "" = 전체, best: 개념글만, q: 제목+내용 검색, field: title|all|author
pub fn list(cat: &str, best: bool, q: &str, field: &str, page: usize) -> ListResult {
    let d = match db().lock() { Ok(d) => d, Err(_) => return ListResult { notices: vec![], posts: vec![], total: 0, pages: 1 } };
    let q = q.trim().to_lowercase();
    let mut all: Vec<Post> = d.posts.iter().rev().filter(|p| {
        (cat.is_empty() || p.cat == cat)
            && (!best || p.is_best())
            && (q.is_empty() || match field {
                "author" => p.author_name.to_lowercase().contains(&q),
                "all" => p.title.to_lowercase().contains(&q) || p.body.to_lowercase().contains(&q),
                _ => p.title.to_lowercase().contains(&q),
            })
    }).cloned().collect();
    // 공지는 전체/공지 탭 첫 페이지 위에 고정
    let mut notices = Vec::new();
    if q.is_empty() {
        notices = all.iter().filter(|p| p.is_notice()).cloned().collect();
        all.retain(|p| !p.is_notice());
    }
    let total = all.len();
    let pages = ((total + PER_PAGE - 1) / PER_PAGE).max(1);
    let page = page.clamp(1, pages);
    let mut posts: Vec<Post> = all.into_iter().skip((page - 1) * PER_PAGE).take(PER_PAGE).collect();
    drop(d);
    for p in notices.iter_mut().chain(posts.iter_mut()) { p.admin = crate::auth::is_admin_id(&p.author); }
    ListResult { notices, posts, total, pages }
}

pub fn view(id: u64, viewer: &str) -> Option<(Post, Vec<Comment>, bool)> {
    let mut d = db().lock().ok()?;
    let key = (id, viewer.to_string());
    let first = !d.viewed.contains(&key);
    if first { d.viewed.insert(key); }
    let i = d.posts.iter().position(|p| p.id == id)?;
    if first { d.posts[i].views += 1; save_posts(&d); }
    let mut p = d.posts[i].clone();
    p.admin = crate::auth::is_admin_id(&p.author);
    let cs = d.comments.iter().filter(|c| c.post == id).cloned().collect();
    let voted = d.votes.contains(&(id, viewer.to_string()));
    Some((p, cs, voted))
}

pub fn get(id: u64) -> Option<Post> {
    db().lock().ok()?.posts.iter().find(|p| p.id == id).cloned()
}

/// 이웃 글 (이전=더 오래된, 다음=더 최근)
pub fn neighbors(id: u64) -> (Option<Post>, Option<Post>) {
    let Ok(d) = db().lock() else { return (None, None) };
    let prev = d.posts.iter().filter(|p| p.id < id).max_by_key(|p| p.id).cloned();
    let next = d.posts.iter().filter(|p| p.id > id).min_by_key(|p| p.id).cloned();
    (prev, next)
}

pub fn add(author: &str, author_name: &str, is_admin: bool, cat: &str, title: &str, body: &str) -> Result<u64, &'static str> {
    let title = title.trim();
    let body = body.trim();
    let cat = if CATS.contains(&cat) { cat } else { "일반" };
    if cat == "공지" && !is_admin { return Err("공지 고정은 관리자만 할 수 있어요."); }
    if title.is_empty() || title.chars().count() > 100 { return Err("제목을 1~100자로 입력해 주세요."); }
    if body.is_empty() || body.chars().count() > 20000 { return Err("내용을 입력해 주세요. (20000자 이내)"); }
    let mut d = db().lock().map_err(|_| "잠시 후 다시 시도해 주세요.")?;
    let id = d.posts.iter().map(|p| p.id).max().unwrap_or(0) + 1;
    d.posts.push(Post {
        id, author: author.into(), author_name: author_name.into(), time: crate::auth::now_secs(),
        title: title.into(), body: body.into(), cat: cat.into(), views: 0, up: 0, down: 0, ncomments: 0, admin: false,
    });
    save_posts(&d);
    Ok(id)
}

pub fn edit(id: u64, actor: &str, is_admin: bool, cat: &str, title: &str, body: &str) -> Result<(), &'static str> {
    let title = title.trim();
    let body = body.trim();
    let cat = if CATS.contains(&cat) { cat } else { "일반" };
    if cat == "공지" && !is_admin { return Err("공지 고정은 관리자만 할 수 있어요."); }
    if title.is_empty() || title.chars().count() > 100 { return Err("제목을 1~100자로 입력해 주세요."); }
    if body.is_empty() { return Err("내용을 입력해 주세요."); }
    let mut d = db().lock().map_err(|_| "잠시 후 다시 시도해 주세요.")?;
    let Some(i) = d.posts.iter().position(|p| p.id == id) else { return Err("글을 찾지 못했어요.") };
    if d.posts[i].author != actor { return Err("본인 글만 고칠 수 있어요."); }
    d.posts[i].cat = cat.into();
    d.posts[i].title = title.into();
    d.posts[i].body = body.into();
    save_posts(&d);
    Ok(())
}

pub fn delete(id: u64, actor: &str, is_admin: bool) -> bool {
    let Ok(mut d) = db().lock() else { return false };
    let before = d.posts.len();
    d.posts.retain(|p| !(p.id == id && (is_admin || p.author == actor)));
    if d.posts.len() == before { return false; }
    d.comments.retain(|c| c.post != id);
    d.votes.retain(|(p, _)| *p != id);
    save_posts(&d); save_comments(&d); save_votes(&d);
    true
}

pub fn vote(id: u64, user: &str, up: bool) -> Result<(), &'static str> {
    let mut d = db().lock().map_err(|_| "잠시 후 다시 시도해 주세요.")?;
    let Some(i) = d.posts.iter().position(|p| p.id == id) else { return Err("글을 찾지 못했어요.") };
    if d.posts[i].author == user { return Err("본인 글에는 추천할 수 없어요."); }
    let key = (id, user.to_string());
    if d.votes.contains(&key) { return Err("이미 추천/비추천했어요."); }
    d.votes.insert(key);
    if up { d.posts[i].up += 1 } else { d.posts[i].down += 1 }
    save_posts(&d); save_votes(&d);
    Ok(())
}

pub fn add_comment(post: u64, author: &str, author_name: &str, body: &str) -> Result<(), &'static str> {
    let body = body.trim();
    if body.is_empty() || body.chars().count() > 1000 { return Err("댓글을 1~1000자로 입력해 주세요."); }
    let mut d = db().lock().map_err(|_| "잠시 후 다시 시도해 주세요.")?;
    if !d.posts.iter().any(|p| p.id == post) { return Err("글을 찾지 못했어요."); }
    let id = d.comments.iter().map(|c| c.id).max().unwrap_or(0) + 1;
    d.comments.push(Comment { id, post, author: author.into(), author_name: author_name.into(), time: crate::auth::now_secs(), body: body.into() });
    recount(&mut d);
    save_comments(&d);
    Ok(())
}

pub fn delete_comment(cid: u64, actor: &str, is_admin: bool) -> Option<u64> {
    let mut d = db().lock().ok()?;
    let c = d.comments.iter().find(|c| c.id == cid)?.clone();
    if !(is_admin || c.author == actor) { return Some(c.post); }
    d.comments.retain(|x| x.id != cid);
    recount(&mut d);
    save_comments(&d);
    Some(c.post)
}
