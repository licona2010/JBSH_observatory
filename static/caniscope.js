// ===== 설정: 값이 다르면 여기만 고치세요 =====
const CIS_SITE = { lat: 36.014, lon: 127.036 };   // 천문대 위치 (북위, 동경)

// 슬라이딩 돔 내부 (단위: m). 화이트보드 실측값 기준
// x: 서쪽 벽(0)에서 동쪽으로, y: 남쪽 벽(0)에서 북쪽으로
const CIS_ROOM = {
  width: 3.92,        // 동서 벽 사이 거리
  depth: 6.75,        // 남북 길이
  pierBase: 1.12,     // 기본 지지대 높이 (광축 높이)
  hEast: 3.42,        // 동쪽 벽 (평평)
  hSouth: 1.65,       // 남쪽 벽 (평평)
  hNorth: 1.65,       // 북쪽 벽 (평평)
  archPeak: 4.50,     // 서쪽 아치의 가장 높은 곳 (남북 한가운데, 바닥 기준)
  archEnd: 1.65,      // 아치가 남북 끝에서 만나는 높이 (= 남북 벽 높이)
  minAltFloor: 10     // 막는 것이 없는 방향의 최소 고도
};
// 서쪽은 남북으로 누운 아치(반원통)예요. 남북 위치 y에서의 높이를 돌려줘요.
function archHeight(y) {
  const L = CIS_ROOM.depth, c = L / 2, s = CIS_ROOM.archPeak - CIS_ROOM.archEnd;
  const R = (c * c + s * s) / (2 * s);          // 세 점을 지나는 원호의 반지름
  const y0 = CIS_ROOM.archPeak - R;             // 원 중심의 높이
  const dy = Math.min(Math.abs(y - c), c);
  return y0 + Math.sqrt(Math.max(0, R * R - dy * dy));
}
const CIS_TELESCOPES = [
  { id: "toa150b",   name: "TAKAHASHI TOA-150B",     dome: "슬라이딩 돔", aperture: 150, pos: [3.0, 2.0], riser: 0.60 },
  { id: "cdk125",    name: "PlaneWave CDK12.5",      dome: "슬라이딩 돔", aperture: 318, pos: [1.0, 2.0], riser: 0.60 },
  { id: "lunt152",   name: "Lunt 152mm Doppler True", dome: "슬라이딩 돔", aperture: 152, pos: [3.0, 4.0], solarOnly: true },
  { id: "metaspace", name: "메타스페이스 뉴턴 망원경", dome: "슬라이딩 돔", aperture: 200, pos: [1.0, 4.0] },
  { id: "cdk17",     name: "PlaneWave CDK17",        dome: "원형 돔",     aperture: 432, minAlt: 20 }
];
const CIS_SUN_MIN_ALT = 10;   // 태양 망원경은 태양이 이 고도 이상일 때만 사용
// ===========================================
const RAD = Math.PI / 180;
const jd = ms => ms / 86400000 + 2440587.5;
function sunEq(ms) {
  const n = jd(ms) - 2451545.0;
  const L = (280.460 + 0.9856474 * n) % 360;
  const g = ((357.528 + 0.9856003 * n) % 360) * RAD;
  const lam = (L + 1.915 * Math.sin(g) + 0.020 * Math.sin(2 * g)) * RAD;
  const eps = (23.439 - 0.0000004 * n) * RAD;
  return { ra: Math.atan2(Math.cos(eps) * Math.sin(lam), Math.cos(lam)) / RAD / 15,
           dec: Math.asin(Math.sin(eps) * Math.sin(lam)) / RAD };
}
// 적경(시), 적위(도) -> 고도, 방위각(북=0, 동=90)
function altAz(raH, decD, ms) {
  const gmst = 280.46061837 + 360.98564736629 * (jd(ms) - 2451545.0);
  const H = (gmst + CIS_SITE.lon - raH * 15) * RAD;
  const phi = CIS_SITE.lat * RAD, d = decD * RAD;
  const sinAlt = Math.sin(phi) * Math.sin(d) + Math.cos(phi) * Math.cos(d) * Math.cos(H);
  const alt = Math.asin(sinAlt) / RAD;
  let az = Math.atan2(Math.sin(H), Math.cos(H) * Math.sin(phi) - Math.tan(d) * Math.cos(phi)) / RAD + 180;
  return { alt, az: (az + 360) % 360 };
}
function sunAltAz(ms) { const s = sunEq(ms); return altAz(s.ra, s.dec, ms); }
// 시각에 따라 위치가 변하는 천체(행성·달)도 다루기 위한 공통 함수
function objAt(obj, ms) {
  if (obj.planet) { const r = cisPlanet(obj.planet, ms); return { ra: r.ra, dec: r.dec, mag: r.mag }; }
  if (obj.moon)   { const r = cisMoon(ms); return { ra: r.ra, dec: r.dec, mag: r.mag }; }
  return { ra: obj.ra, dec: obj.dec, mag: obj.mag };
}
const limitMag = ap => 7.7 + 5 * Math.log10(ap / 10);   // 육안 한계등급 근사식 (구경 cm)

// 네 벽(서쪽 아치 / 동 342 / 남 165 / 북 165) 중 그 방향에서 처음 만나는 벽
function wallHit(pos, azDeg) {
  const a = azDeg * RAD, dx = Math.sin(a), dy = Math.cos(a);
  let best = null;
  const try_ = (d, kind, hx, hy) => {
    if (!(d > 1e-9) || (best && d >= best.d)) return;
    const x = pos[0] + d * dx, y = pos[1] + d * dy;
    if (x < -1e-6 || x > CIS_ROOM.width + 1e-6 || y < -1e-6 || y > CIS_ROOM.depth + 1e-6) return;
    best = { d, h: kind === "west" ? archHeight(y) : kind === "east" ? CIS_ROOM.hEast
                 : kind === "south" ? CIS_ROOM.hSouth : CIS_ROOM.hNorth, wall: kind };
  };
  if (dx < -1e-9) try_(pos[0] / -dx, "west");
  if (dx > 1e-9)  try_((CIS_ROOM.width - pos[0]) / dx, "east");
  if (dy < -1e-9) try_(pos[1] / -dy, "south");
  if (dy > 1e-9)  try_((CIS_ROOM.depth - pos[1]) / dy, "north");
  return best;
}
function wallDistance(pos, azDeg) { const w = wallHit(pos, azDeg); return w ? w.d : Infinity; }
// 지지대를 늘린 뒤의 광축 높이
function axisHeight(tel) { return CIS_ROOM.pierBase + (tel.riserUsed || 0); }
// 그 방향에서 벽에 가리지 않으려면 필요한 최소 고도
function minAltAt(tel, azDeg) {
  if (!tel.pos) return tel.minAlt;
  const w = wallHit(tel.pos, azDeg);
  if (!w) return CIS_ROOM.minAltFloor;
  const up = w.h - axisHeight(tel);
  if (up <= 0) return CIS_ROOM.minAltFloor;
  return Math.max(CIS_ROOM.minAltFloor, Math.atan2(up, w.d) / RAD);
}
// 한 시점에서 망원경으로 관측 가능한지. 불가면 이유를 돌려줌
function check(tel, obj, ms, nightAlt) {
  const sun = sunAltAz(ms);
  if (obj.sun) {
    if (!tel.solarOnly) return { ok: false, why: "태양 전용 장비가 아니라서 태양은 관측할 수 없어요", never: true };
    const sp = sunAltAz(ms), needS = minAltAt(tel, sp.az);
    if (sun.alt < CIS_SUN_MIN_ALT) return { ok: false, why: "태양 고도가 낮아요 (" + sun.alt.toFixed(1) + "°)" };
    if (sun.alt < needS) return { ok: false, why: "벽에 가려요 (태양 고도 " + sun.alt.toFixed(1) + "°, 최소 " + needS.toFixed(1) + "° 필요)" };
    return { ok: true };
  }
  if (tel.solarOnly) return { ok: false, why: "태양 전용 망원경이에요", never: true };
  const eph = objAt(obj, ms);
  if (eph.mag > limitMag(tel.aperture)) return { ok: false, why: "너무 어두워요 (한계등급 " + limitMag(tel.aperture).toFixed(1) + "등급)", never: true };
  const p = altAz(eph.ra, eph.dec, ms);
  if (sun.alt > nightAlt) return { ok: false, why: "아직 밤이 아니에요 (태양 고도 " + sun.alt.toFixed(1) + "°)" };
  const need = minAltAt(tel, p.az);
  if (p.alt < need) return { ok: false, why: "벽에 가려요 (고도 " + p.alt.toFixed(1) + "°, 이 방위에서 최소 " + need.toFixed(1) + "° 필요)" };
  return { ok: true };
}
const kstParts = ms => { const d = new Date(ms + 9 * 3600000); return { y: d.getUTCFullYear(), m: d.getUTCMonth() + 1, d: d.getUTCDate(), hh: d.getUTCHours(), mm: d.getUTCMinutes() }; };
const pad = n => String(n).padStart(2, "0");
function fmt(ms) { const p = kstParts(ms); return (p.m) + "월 " + p.d + "일 " + pad(p.hh) + ":" + pad(p.mm); }
function fmtDay(ms) { const p = kstParts(ms); return p.y + "-" + p.m + "-" + p.d; }
const endOfTodayKst = ms => { const p = kstParts(ms); return Date.UTC(p.y, p.m - 1, p.d + 1) - 9 * 3600000; };

// 앞으로 처음 관측 가능해지는 시각 (10분 간격, 최대 1년)
function nextOk(tel, obj, from, nightAlt) {
  for (let t = from, i = 0; i < 52560; i++, t += 600000) if (check(tel, obj, t, nightAlt).ok) return t;
  return null;
}
// 지금부터 관측 가능한 상태가 끝나는 시각 (10분 간격, 최대 24시간)
function okUntil(tel, obj, from, nightAlt) {
  for (let t = from, i = 0; i < 144; i++, t += 600000) if (!check(tel, obj, t, nightAlt).ok) return t;
  return null;
}
function evaluate(tel, obj, now, nightAlt) {
  const r = check(tel, obj, now, nightAlt);
  if (r.ok) {
    const end = okUntil(tel, obj, now, nightAlt);
    return { state: "ok", text: "관측 가능", sub: end ? fmt(end) + "까지" : "앞으로 24시간 이상 가능" };
  }
  if (r.never) return { state: "no", text: "관측 불가", sub: r.why };
  const nx = nextOk(tel, obj, now, nightAlt);
  if (nx === null) return { state: "no", text: "관측 불가", sub: r.why + " · 1년 안에 가능한 때가 없어요" };
  const today = nx < endOfTodayKst(now);
  return today
    ? { state: "wait", text: "오늘 " + fmt(nx).split(" ").slice(2).join(" ") + "부터 가능", sub: "지금은 " + r.why }
    : { state: "no", text: "오늘은 완전히 불가", sub: fmt(nx) + "부터 가능 · 지금은 " + r.why };
}

function parseObject(q) {
  q = q.trim();
  if (!q) return null;
  if (/^(태양|sun)$/i.test(q)) return { sun: true, name: "태양", mag: -26.7 };
  if (/^(달|moon|루나)$/i.test(q)) return { moon: true, name: "달" };
  const pk = CIS_PLANETS[q] ? q : CIS_PLANET_ALIAS[q.toLowerCase()];
  if (pk && CIS_PLANETS[pk]) return { planet: pk, name: pk };
  const norm = s => s.toLowerCase().replace(/\s+/g, "");
  const key = norm(q);
  let hit = CIS_CATALOG.find(c => norm(c[0]) === key || norm(c[0].split(" ")[0]) === key);
  if (!hit) hit = CIS_CATALOG.find(c => norm(c[0]).includes(key));
  return hit ? { name: hit[0], ra: hit[1], dec: hit[2], mag: hit[3] } : null;
}
// 입력한 관측 시각 (한국 시간). 비어 있으면 현재 시각
function chosenTime() {
  const v = document.getElementById("cis-time").value;
  if (!v) return Date.now();
  const [d, t] = v.split("T"); const [y, mo, da] = d.split("-").map(Number); const [hh, mi] = t.split(":").map(Number);
  return Date.UTC(y, mo - 1, da, hh, mi) - 9 * 3600000;
}
function nowLocalValue() { const p = kstParts(Date.now()); return p.y + "-" + pad(p.m) + "-" + pad(p.d) + "T" + pad(p.hh) + ":" + pad(p.mm); }
function render() {
  const out = document.getElementById("cis-out");
  const nightAlt = -18;   // 천문박명 기준
  let obj;
  if (document.getElementById("cis-mode").value === "coord") {
    const num = id => { const v = document.getElementById(id).value.trim(); return v === "" ? 0 : parseFloat(v); };
    const rh = num("cis-ra-h"), rm = num("cis-ra-m"), rs = num("cis-ra-s");
    const dsg = parseFloat(document.getElementById("cis-dec-sign").value);
    const dd = num("cis-dec-d"), dm = num("cis-dec-m"), ds = num("cis-dec-s");
    const mag = parseFloat(document.getElementById("cis-mag").value);
    const bad = [rh, rm, rs, dd, dm, ds].some(isNaN)
      || rh < 0 || rh > 23 || rm < 0 || rm >= 60 || rs < 0 || rs >= 60
      || dd < 0 || dd > 90 || dm < 0 || dm >= 60 || ds < 0 || ds >= 60;
    const ra = rh + rm / 60 + rs / 3600;
    const dec = dsg * (dd + dm / 60 + ds / 3600);
    if (bad || Math.abs(dec) > 90 || isNaN(mag)) { out.innerHTML = '<p class="cis-msg">적경은 0~23h 0~59m 0~59s, 적위는 0~90° 0~59\' 0~59", 등급을 입력해 주세요.</p>'; return; }
    const sx = (v, u) => Math.floor(v) + u;
    const nm = "적경 " + sx(rh,"h ") + sx(rm,"m ") + rs.toFixed(1) + "s / 적위 " + (dsg<0?"−":"+") + sx(dd,"° ") + sx(dm,"' ") + ds.toFixed(1) + '"';
    obj = { name: nm, ra, dec, mag };
  } else {
    obj = parseObject(document.getElementById("cis-q").value);
    if (!obj) { out.innerHTML = '<p class="cis-msg">목록에서 찾지 못했어요. 이름이나 M번호(예: M31)를 입력해 보세요.</p>'; return; }
  }
  for (const t of CIS_TELESCOPES) {
    const el = document.getElementById("cis-riser-" + t.id);
    t.riserUsed = el ? Math.min(t.riser, Math.max(0, (parseFloat(el.value) || 0) / 100)) : 0;
  }
  const now = chosenTime();
  const sun = sunAltAz(now);
  const day = sun.alt > nightAlt;
  let head = '<h2 class="cis-obj">' + obj.name + '</h2><ul class="cis-info">';
  if (!obj.sun) {
    const e0 = objAt(obj, now), p = altAz(e0.ra, e0.dec, now);
    head += "<li>현재 고도 " + p.alt.toFixed(1) + "° · 방위각 " + p.az.toFixed(1) + "° · " + e0.mag + "등급</li>";
    head += "<li>적경 " + e0.ra.toFixed(3) + "시 · 적위 " + e0.dec.toFixed(2) + "°</li>";
  }
  head += "<li>태양 고도 " + sun.alt.toFixed(1) + "° · 방위각 " + sun.az.toFixed(1) + "° · " + (sun.alt > 0 ? "낮" : (day ? "박명" : "밤")) + "</li>";
  head += "<li>기준 시각 " + fmt(now) + " (한국 시간)</li></ul><ul class=\"cis-list\">";
  for (const t of CIS_TELESCOPES) {
    const r = evaluate(t, obj, now, nightAlt);
    head += '<li class="cis-' + r.state + '"><div><a href="/equipment/' + t.id + '">' + t.name + '</a><span class="cis-dome">' + t.dome + (t.riser ? " · 지지대 " + Math.round(axisHeight(t) * 100) + " cm" : "") + '</span></div><div class="cis-res"><b>' + r.text + '</b><span>' + r.sub + '</span></div></li>';
  }
  out.innerHTML = head + "</ul>";
}
function init() {
  const dl = document.getElementById("cis-names");
  const extra = ["태양", "달"].concat(Object.keys(CIS_PLANETS));
  dl.innerHTML = extra.map(n => '<option value="' + n + '">').join("")
               + CIS_CATALOG.map(c => '<option value="' + c[0] + '">').join("");
  const mode = document.getElementById("cis-mode");
  for (const r of document.querySelectorAll('input[name="cis-mode-r"]'))
    r.addEventListener("change", () => { mode.value = r.value; mode.dispatchEvent(new Event("change")); });
  const sync = () => { const c = mode.value === "coord"; document.getElementById("cis-name-row").hidden = c; document.getElementById("cis-coord-row").hidden = !c; };
  mode.addEventListener("change", sync); sync();
  const rb = document.getElementById("cis-risers");
  if (rb) rb.innerHTML = CIS_TELESCOPES.filter(t => t.riser).map(t =>
    '<div class="cis-field"><label for="cis-riser-' + t.id + '">' + t.name + ' 지지대 추가 (cm)</label>' +
    '<input id="cis-riser-' + t.id + '" type="number" min="0" max="' + Math.round(t.riser * 100) + '" step="1" value="0"></div>').join("");
  document.getElementById("cis-time").value = nowLocalValue();
  document.getElementById("cis-now").addEventListener("click", () => { document.getElementById("cis-time").value = nowLocalValue(); render(); });
  document.getElementById("cis-form").addEventListener("submit", e => { e.preventDefault(); render(); });
}
if (typeof document !== "undefined") document.addEventListener("DOMContentLoaded", init);
if (typeof module !== "undefined") module.exports = { altAz, archHeight, wallHit, objAt, parseObject, sunAltAz, check, evaluate, minAltAt, wallDistance, axisHeight, CIS_TELESCOPES, CIS_ROOM };
