/** Lab 1: Godel Polar Light-Cone Field, Exact RK4 Null Teardrop & Raychaudhuri Focusing */

const RC = Math.asinh(1);

function sizeCanvasHiDPI(canvas) {
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const w = canvas.clientWidth || 520;
  const h = canvas.clientHeight || 290;
  const tw = Math.round(w * dpr);
  const th = Math.round(h * dpr);
  if (canvas.width !== tw || canvas.height !== th) {
    canvas.width = tw;
    canvas.height = th;
  }
  const ctx = canvas.getContext("2d");
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  return { ctx, w, h };
}

export function initGodelSim(data) {
  const polarCanvas = document.getElementById("g-polar-canvas");
  const rcCanvas = document.getElementById("g-rc-canvas");
  const rSl = document.getElementById("g-r-slider");
  const omSl = document.getElementById("g-om-slider");
  const thSl = document.getElementById("g-th-slider");
  const playBtn = document.getElementById("g-play-btn");
  const ctcBadge = document.getElementById("g-ctc-badge");

  const rOut = document.getElementById("g-r-out");
  const omOut = document.getElementById("g-om-out");
  const thOut = document.getElementById("g-th-out");
  const gppOut = document.getElementById("g-gpp-out");
  const lcOut = document.getElementById("g-lc-out");
  const tauOut = document.getElementById("g-tau-out");
  const kpiRc = document.getElementById("g-kpi-rc");
  const kpiDrift = document.getElementById("g-kpi-drift");
  const kpiDust = document.getElementById("g-kpi-dust");

  const geoX = data.godelLab?.null_geodesic?.x || [];
  const geoY = data.godelLab?.null_geodesic?.y || [];
  const summary = data.godelLab?.summary || {};
  kpiRc.textContent = (summary.r_c || RC).toFixed(6);
  kpiDrift.textContent = Number(summary.geo_norm_err || 3.89e-13).toExponential(2);
  kpiDust.textContent = `${Number(summary.dust_eq?.theta_dot_dust || 1.92e-10).toExponential(2)} (θ̇ = 0)`;

  const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  let playing = !reduced;
  let phaseIdx = 0;
  let pSize = sizeCanvasHiDPI(polarCanvas);
  let rSize = sizeCanvasHiDPI(rcCanvas);

  playBtn.setAttribute("aria-pressed", String(playing));
  playBtn.textContent = playing ? "Pause Orbit" : "Play Orbit";

  function metricAt(r, om) {
    const s = Math.sinh(r);
    const s2 = s * s;
    const a2 = 2 / (om * om);
    return {
      gtt: a2,
      gtp: a2 * Math.SQRT2 * s2,
      gpp: a2 * (s2 * s2 - s2),
      s,
    };
  }

  function updateReadouts() {
    const rr = parseFloat(rSl.value);
    const r = rr * RC;
    const om = parseFloat(omSl.value);
    const th0 = parseFloat(thSl.value);
    const { gpp, s } = metricAt(r, om);
    const isCtc = gpp > 1e-9;
    const root = 2 * om;
    const lc = (Math.PI / 2 + Math.atan(th0 / root)) / om;
    const lcFlat = th0 < 0 ? (2 / Math.abs(th0)).toFixed(3) : "∞";
    const tau = isCtc ? (2 * Math.PI * Math.sqrt(gpp)).toFixed(3) : "— (spacelike)";

    rOut.textContent = `${rr.toFixed(2)} (r = ${r.toFixed(3)})`;
    omOut.textContent = `${om.toFixed(2)} rad/u`;
    thOut.textContent = th0.toFixed(2);
    gppOut.textContent = `${gpp >= 0 ? "+" : ""}${gpp.toFixed(3)}${isCtc ? " > 0 (CTC!)" : " ≤ 0"}`;
    lcOut.textContent = `${lc.toFixed(3)} vs ${lcFlat}`;
    tauOut.textContent = tau;

    ctcBadge.textContent = isCtc ? "CTC active (g_φφ > 0)" : Math.abs(gpp) < 1e-6 ? "Null Horizon (r = r_c)" : "Causal Slice (g_φφ < 0)";
    ctcBadge.className = `badge tnum ${isCtc ? "warn" : "ok"}`;
  }

  function drawPolar() {
    const { ctx, w, h } = pSize;
    const rr = parseFloat(rSl.value);
    const r = rr * RC;
    const om = parseFloat(omSl.value);
    const { gpp } = metricAt(r, om);
    const isCtc = gpp > 1e-9;

    ctx.clearRect(0, 0, w, h);
    const bg = ctx.createRadialGradient(w * 0.5, h * 0.52, 10, w * 0.5, h * 0.52, w * 0.55);
    bg.addColorStop(0, "#0E1F3B");
    bg.addColorStop(1, "#060D1A");
    ctx.fillStyle = bg;
    ctx.fillRect(0, 0, w, h);

    const cx = w * 0.5;
    const cy = h * 0.54;
    const scale = Math.min(w, h) * 0.27;
    const rHor = RC * scale;

    // Shaded CTC zone outside r_c
    ctx.save();
    ctx.beginPath();
    ctx.rect(0, 0, w, h);
    ctx.arc(cx, cy, rHor, 0, Math.PI * 2, true);
    ctx.fillStyle = "rgba(240, 106, 75, 0.08)";
    ctx.fill();
    ctx.restore();

    // Critical radius r_c ring
    ctx.strokeStyle = "#94A3B8";
    ctx.setLineDash([5, 4]);
    ctx.lineWidth = 1.3;
    ctx.beginPath();
    ctx.arc(cx, cy, rHor, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);

    // Active user shell r
    ctx.strokeStyle = isCtc ? "#F06A4B" : "#38BDF8";
    ctx.lineWidth = 2.2;
    ctx.beginPath();
    ctx.arc(cx, cy, r * scale, 0, Math.PI * 2);
    ctx.stroke();

    // Ring of mini radially tipping light-cone fans on user shell
    const cones = 12;
    const tiltRatio = Math.min(1.35, rr);
    for (let k = 0; k < cones; k++) {
      const ang = (k / cones) * Math.PI * 2;
      const ox = cx + r * scale * Math.cos(ang);
      const oy = cy + r * scale * Math.sin(ang);
      const tangent = ang + Math.PI / 2;
      const tip = tangent - (1 - tiltRatio) * 0.55;
      const spread = 0.42;
      ctx.fillStyle = isCtc ? "rgba(240, 106, 75, 0.34)" : "rgba(56, 189, 248, 0.28)";
      ctx.beginPath();
      ctx.moveTo(ox, oy);
      ctx.lineTo(ox + 20 * Math.cos(tip - spread), oy + 20 * Math.sin(tip - spread));
      ctx.lineTo(ox + 20 * Math.cos(tip + spread), oy + 20 * Math.sin(tip + spread));
      ctx.closePath();
      ctx.fill();
    }

    // Exact RK4 closed null geodesic teardrop (scaled relative to origin up to r_c)
    if (geoX.length) {
      ctx.strokeStyle = "#34D399";
      ctx.lineWidth = 2;
      ctx.beginPath();
      for (let i = 0; i < geoX.length; i++) {
        const px = cx + geoX[i] * scale;
        const py = cy - geoY[i] * scale;
        if (i === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
      }
      ctx.stroke();

      const idx = Math.floor(phaseIdx) % geoX.length;
      const dotX = cx + geoX[idx] * scale;
      const dotY = cy - geoY[idx] * scale;
      ctx.fillStyle = "#6EE7B7";
      ctx.beginPath();
      ctx.arc(dotX, dotY, 4.5, 0, Math.PI * 2);
      ctx.fill();
    }

    ctx.font = "500 11.5px 'IBM Plex Mono', monospace";
    ctx.fillStyle = "#CBD5E1";
    ctx.fillText(`r_c = ${RC.toFixed(3)}`, Math.max(14, w - 98), h - 14);
    ctx.fillStyle = "#34D399";
    ctx.fillText("RK4 null orbit (r_max = r_c)", 14, 22);
    ctx.fillStyle = isCtc ? "#FCA5A5" : "#7DD3FC";
    ctx.fillText(isCtc ? "CTC zone: cones tip past tangent" : "Causal zone: cones inside circle", 14, h - 14);
  }

  function drawRaychaudhuri() {
    const { ctx, w, h } = rSize;
    const rr = parseFloat(rSl.value);
    const r = rr * RC;
    const om = parseFloat(omSl.value);
    const th0 = parseFloat(thSl.value);
    const { gtt, gtp, gpp } = metricAt(r, om);
    const isCtc = gpp > 1e-9;
    const root = 2 * om;
    const lc = (Math.PI / 2 + Math.atan(th0 / root)) / om;

    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = "#081222";
    ctx.fillRect(0, 0, w, h);

    // Top band: Local (phi, t) light cone diagram
    const splitY = 112;
    ctx.strokeStyle = "rgba(148,163,184,0.16)";
    ctx.lineWidth = 1;
    ctx.beginPath(); ctx.moveTo(12, splitY); ctx.lineTo(w - 12, splitY); ctx.stroke();

    const lx = w * 0.5, ly = 72, arm = 64;
    const disc = Math.sqrt(Math.max(0, gtp * gtp - gtt * gpp));
    const mRight = (-gtp + disc) / gtt;
    const mLeft = (-gtp - disc) / gtt;
    const ry = ly - Math.max(-0.75, Math.min(1.1, mRight)) * arm;
    const lyLeft = ly + Math.max(-1.1, Math.min(1.1, mLeft)) * arm;

    ctx.fillStyle = isCtc ? "rgba(240, 106, 75, 0.25)" : "rgba(56, 189, 248, 0.22)";
    ctx.beginPath(); ctx.moveTo(lx, ly); ctx.lineTo(lx + arm, ry); ctx.lineTo(lx - arm, lyLeft); ctx.closePath(); ctx.fill();
    ctx.strokeStyle = "rgba(148,163,184,0.35)";
    ctx.beginPath(); ctx.moveTo(lx - arm - 18, ly); ctx.lineTo(lx + arm + 18, ly); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(lx, ly + 28); ctx.lineTo(lx, ly - 52); ctx.stroke();
    ctx.strokeStyle = isCtc ? "#F06A4B" : "#38BDF8";
    ctx.lineWidth = 2;
    ctx.beginPath(); ctx.moveTo(lx - arm, lyLeft); ctx.lineTo(lx, ly); ctx.lineTo(lx + arm, ry); ctx.stroke();

    ctx.font = "500 11px 'IBM Plex Mono', monospace";
    ctx.fillStyle = "#94A3B8";
    ctx.fillText("(φ, t) future cone", 14, 20);
    ctx.fillText("dt = 0", lx + arm + 6, ly + 4);
    ctx.fillStyle = isCtc ? "#FCA5A5" : "#7DD3FC";
    ctx.fillText(isCtc ? "+φ tips below dt=0" : "+φ stays future-causal", 14, splitY - 12);

    // Bottom band: Raychaudhuri expansion curves
    const padL = 38, padR = 16, padT = splitY + 22, padB = 22;
    const maxLam = 3.2;
    const mx = (l) => padL + (l / maxLam) * (w - padL - padR);
    const my = (th) => padT + ((2.0 - th) / 7.0) * (h - padT - padB);

    ctx.strokeStyle = "rgba(148,163,184,0.22)";
    ctx.lineWidth = 1;
    ctx.beginPath(); ctx.moveTo(padL, my(0)); ctx.lineTo(w - padR, my(0)); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(padL, padT); ctx.lineTo(padL, h - padB); ctx.stroke();

    // Dust vorticity balance theta = 0
    ctx.strokeStyle = "#34D399";
    ctx.setLineDash([5, 4]);
    ctx.lineWidth = 1.6;
    ctx.beginPath(); ctx.moveTo(mx(0), my(0)); ctx.lineTo(mx(maxLam), my(0)); ctx.stroke();
    ctx.setLineDash([]);

    // Flat vacuum curve
    ctx.strokeStyle = "#94A3B8";
    ctx.setLineDash([3, 3]);
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    let fOn = false;
    for (let l = 0; l <= maxLam; l += 0.025) {
      const den = 1 + 0.5 * th0 * l;
      if (den <= 0.08) break;
      const val = th0 / den;
      if (val < -5 || val > 2.0) break;
      const px = mx(l), py = my(val);
      if (!fOn) { ctx.moveTo(px, py); fOn = true; } else ctx.lineTo(px, py);
    }
    ctx.stroke();
    ctx.setLineDash([]);

    // Godel null focusing curve + caustic vertical line
    if (lc <= maxLam) {
      ctx.strokeStyle = "rgba(245, 158, 11, 0.35)";
      ctx.setLineDash([2, 3]);
      ctx.beginPath(); ctx.moveTo(mx(lc), padT); ctx.lineTo(mx(lc), h - padB); ctx.stroke();
      ctx.setLineDash([]);
    }
    ctx.strokeStyle = "#F59E0B";
    ctx.lineWidth = 2.4;
    ctx.beginPath();
    let gOn = false;
    for (let l = 0; l < lc * 0.992 && l <= maxLam; l += 0.015) {
      const val = -root * Math.tan(om * l - Math.atan(th0 / root));
      if (val < -5 || val > 2.0) continue;
      const px = mx(l), py = my(val);
      if (!gOn) { ctx.moveTo(px, py); gOn = true; } else ctx.lineTo(px, py);
    }
    ctx.stroke();

    ctx.fillStyle = "#FBBF24";
    ctx.fillText(`Godel null θ(λ) caustic @ ${lc.toFixed(2)}`, padL + 8, padT + 11);
    ctx.fillStyle = "#34D399";
    ctx.fillText("Dust balance (2ω² = R_uu)", padL + 8, my(0) - 6);
  }

  function redrawStatic() {
    updateReadouts();
    drawPolar();
    drawRaychaudhuri();
  }

  [rSl, omSl, thSl].forEach((el) => el.addEventListener("input", redrawStatic));
  document.querySelectorAll("[data-r-preset]").forEach((btn) => {
    btn.addEventListener("click", () => {
      rSl.value = btn.dataset.rPreset;
      redrawStatic();
    });
  });

  playBtn.addEventListener("click", () => {
    playing = !playing;
    playBtn.setAttribute("aria-pressed", String(playing));
    playBtn.textContent = playing ? "Pause Orbit" : "Play Orbit";
  });

  window.addEventListener("resize", () => {
    pSize = sizeCanvasHiDPI(polarCanvas);
    rSize = sizeCanvasHiDPI(rcCanvas);
    drawPolar();
    drawRaychaudhuri();
  });

  function tick() {
    if (playing && geoX.length && !document.getElementById("panel-godel").hidden) {
      phaseIdx = (phaseIdx + 0.65) % geoX.length;
      drawPolar();
    }
    requestAnimationFrame(tick);
  }

  redrawStatic();
  requestAnimationFrame(tick);
  return {
    resize: () => {
      pSize = sizeCanvasHiDPI(polarCanvas);
      rSize = sizeCanvasHiDPI(rcCanvas);
      redrawStatic();
    },
  };
}
