// 태양계 천체 위치 계산 (Standish 궤도요소 근사, 1800~2050년)
const CIS_PLANETS = {
  "수성": { k:"mercury", H:-0.42, el:[0.38709927,0.20563593,7.00497902,252.25032350,77.45779628,48.33076593,
                                      0.00000037,0.00001906,-0.00594749,149472.67411175,0.16047689,-0.12534081] },
  "금성": { k:"venus", H:-4.40, el:[0.72333566,0.00677672,3.39467605,181.97909950,131.60246718,76.67984255,
                                     0.00000390,-0.00004107,-0.00078890,58517.81538729,0.00268329,-0.27769418] },
  "화성": { k:"mars", H:-1.52, el:[1.52371034,0.09339410,1.84969142,-4.55343205,-23.94362959,49.55953891,
                                    0.00001847,0.00007882,-0.00813131,19140.30268499,0.44441088,-0.29257343] },
  "목성": { k:"jupiter", H:-9.40, el:[5.20288700,0.04838624,1.30439695,34.39644051,14.72847983,100.47390909,
                                       -0.00011607,-0.00013253,-0.00183714,3034.74612775,0.21252668,0.20469106] },
  "토성": { k:"saturn", H:-8.88, el:[9.53667594,0.05386179,2.48599187,49.95424423,92.59887831,113.66242448,
                                      -0.00125060,-0.00050991,0.00193609,1222.49362201,-0.41897216,-0.28867794] },
  "천왕성": { k:"uranus", H:-7.19, el:[19.18916464,0.04725744,0.77263783,313.23810451,170.95427630,74.01692503,
                                        -0.00196176,-0.00004397,-0.00242939,428.48202785,0.40805281,0.04240589] },
  "해왕성": { k:"neptune", H:-6.87, el:[30.06992276,0.00859048,1.77004347,-55.12002969,44.96476227,131.78422574,
                                         0.00026291,0.00005105,0.00035372,218.45945325,-0.32241464,-0.00508664] }
};
const CIS_EARTH_EL = [1.00000261,0.01671123,-0.00001531,100.46457166,102.93768193,0.0,
                      0.00000562,-0.00004392,-0.01294668,35999.37244981,0.32327364,0.0];
const CIS_PLANET_ALIAS = { "mercury":"수성","venus":"금성","mars":"화성","jupiter":"목성","saturn":"토성","uranus":"천왕성","neptune":"해왕성",
                           "머큐리":"수성","비너스":"금성","마스":"화성","주피터":"목성","새턴":"토성" };

function cisHelio(el, T) {
  const D = Math.PI / 180;
  const a = el[0] + el[6]*T, e = el[1] + el[7]*T, I = (el[2] + el[8]*T)*D;
  const L = (el[3] + el[9]*T)*D, w = (el[4] + el[10]*T)*D, O = (el[5] + el[11]*T)*D;
  const wp = w - O;
  let M = L - w; M = ((M + Math.PI) % (2*Math.PI) + 2*Math.PI) % (2*Math.PI) - Math.PI;
  let E = M + e*Math.sin(M);
  for (let i = 0; i < 12; i++) E -= (E - e*Math.sin(E) - M) / (1 - e*Math.cos(E));
  const xp = a*(Math.cos(E) - e), yp = a*Math.sqrt(1 - e*e)*Math.sin(E);
  const cw = Math.cos(wp), sw = Math.sin(wp), cO = Math.cos(O), sO = Math.sin(O), cI = Math.cos(I), sI = Math.sin(I);
  return [ (cw*cO - sw*sO*cI)*xp + (-sw*cO - cw*sO*cI)*yp,
           (cw*sO + sw*cO*cI)*xp + (-sw*sO + cw*cO*cI)*yp,
           (sw*sI)*xp + (cw*sI)*yp ];
}
// 행성의 겉보기 적경(시)·적위(도)·등급
function cisPlanet(name, ms) {
  const p = CIS_PLANETS[name], D = Math.PI/180;
  const T = (ms/86400000 + 2440587.5 - 2451545.0) / 36525;
  const P = cisHelio(p.el, T), E = cisHelio(CIS_EARTH_EL, T);
  const g = [P[0]-E[0], P[1]-E[1], P[2]-E[2]];
  const eps = (23.43929 - 0.0130042*T) * D;
  const x = g[0], y = g[1]*Math.cos(eps) - g[2]*Math.sin(eps), z = g[1]*Math.sin(eps) + g[2]*Math.cos(eps);
  const ra = (Math.atan2(y, x) / D / 15 + 24) % 24;
  const dec = Math.atan2(z, Math.hypot(x, y)) / D;
  const r = Math.hypot(P[0], P[1], P[2]), dl = Math.hypot(x, y, z);
  const mag = p.H + 5*Math.log10(r*dl);
  return { ra, dec, mag: Math.round(mag*10)/10, dist: dl };
}
// 달 (저정밀 근사)
function cisMoon(ms) {
  const D2 = Math.PI/180, T = (ms/86400000 + 2440587.5 - 2451545.0) / 36525;
  const Lp = 218.316 + 481267.881*T, Mp = (134.963 + 477198.867*T)*D2,
        M = (357.529 + 35999.050*T)*D2, Dd = (297.850 + 445267.115*T)*D2, F = (93.272 + 483202.018*T)*D2;
  const lam = (Lp + 6.289*Math.sin(Mp) - 1.274*Math.sin(Mp-2*Dd) + 0.658*Math.sin(2*Dd)
             + 0.214*Math.sin(2*Mp) - 0.186*Math.sin(M) - 0.114*Math.sin(2*F)) * D2;
  const bet = (5.128*Math.sin(F) + 0.281*Math.sin(Mp+F) - 0.278*Math.sin(F-Mp) - 0.173*Math.sin(F-2*Dd)) * D2;
  const eps = (23.43929 - 0.0130042*T) * D2;
  const ra = (Math.atan2(Math.sin(lam)*Math.cos(eps) - Math.tan(bet)*Math.sin(eps), Math.cos(lam)) / D2 / 15 + 24) % 24;
  const dec = Math.asin(Math.sin(bet)*Math.cos(eps) + Math.cos(bet)*Math.sin(eps)*Math.sin(lam)) / D2;
  return { ra, dec, mag: -11.0 };
}
if (typeof module !== "undefined") module.exports = { CIS_PLANETS, CIS_PLANET_ALIAS, cisPlanet, cisMoon };
