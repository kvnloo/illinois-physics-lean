/** Lab 2: UIUC 12 Exercises Simulator + Verbatim Lean 4 Side-by-Side Viewer */

function sizeLightHiDPI(canvas) {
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

export function initUiucSim(data) {
  const exercises = data.exercises || [];
  const listEl = document.getElementById("u-list");
  const filterBtns = [...document.querySelectorAll("#u-filters button")];
  const canvas = document.getElementById("u-canvas");
  const slider = document.getElementById("u-slider");
  const paramLabel = document.getElementById("u-param-label");
  const paramVal = document.getElementById("u-param-val");
  const visTitle = document.getElementById("u-vis-title");
  const courseBadge = document.getElementById("u-course-badge");
  const docEl = document.getElementById("u-doc");
  const wrongDescEl = document.getElementById("u-wrong-desc");
  const leanEl = document.getElementById("u-lean-code");
  const wrongEl = document.getElementById("u-wrong-code");
  const illLinesEl = document.getElementById("u-ill-lines");
  const wrgLinesEl = document.getElementById("u-wrg-lines");

  let activeCourse = "ALL";
  let activeId = exercises[0]?.id || "equalDisplacement";
  let cSize = sizeLightHiDPI(canvas);

  function currentExercise() {
    return exercises.find((e) => e.id === activeId) || exercises[0];
  }

  function paramConfig(ex) {
    switch (ex.simKind) {
      case "kinematics_linear_vs_quad": return { label: "Velocity v (m/s)", unit: "m/s" };
      case "quadratic_time_scale": return { label: "Acceleration a (m/s²)", unit: "m/s²" };
      case "opposing_forces": return { label: "Opposing force fL / fR", unit: "N ratio" };
      case "third_law_pair": return { label: "Interaction force |f_AB|", unit: "N" };
      case "work_kinetic": return { label: "Mass factor m", unit: "kg" };
      case "spring_quadratic": return { label: "Extension scale x / x₀", unit: "×" };
      case "harmonic_phase": return { label: "Oscillator phase θ / π", unit: "π rad" };
      case "stiffness_frequency": return { label: "Stiffness ratio k_new / k", unit: "×" };
      case "series_capacitors": return { label: "Unit capacitance C", unit: "μF" };
      case "lorentz_boost": return { label: "Velocity β = v / c", unit: "c" };
      case "proper_time_cone": return { label: "Spatial separation x / t", unit: "ratio" };
      case "de_broglie": return { label: "Momentum ratio p / p₀", unit: "×" };
      default: return { label: "Parameter", unit: "" };
    }
  }

  function renderList() {
    const visible = activeCourse === "ALL" ? exercises : exercises.filter((e) => e.course === activeCourse);
    if (!visible.some((e) => e.id === activeId) && visible[0]) activeId = visible[0].id;
    listEl.innerHTML = visible
      .map(
        (e) => `
      <button class="ex-chip" type="button" data-ex-id="${e.id}" aria-pressed="${e.id === activeId}">
        <span class="ex-chip-top">${e.no} · ${e.course}</span>
        <span class="ex-chip-name">${e.title}</span>
      </button>`,
      )
      .join("");
    listEl.querySelectorAll(".ex-chip").forEach((btn) => {
      btn.addEventListener("click", () => {
        activeId = btn.dataset.exId;
        renderList();
        renderActive();
      });
    });
  }

  function drawExerciseCanvas() {
    const ex = currentExercise();
    if (!ex) return;
    const { ctx, w, h } = cSize;
    const val = parseFloat(slider.value);
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = "#FFFFFF";
    ctx.fillRect(0, 0, w, h);

    // Subtle scientific grid
    ctx.strokeStyle = "#EEF2F7";
    ctx.lineWidth = 1;
    for (let x = 44; x < w - 16; x += 48) { ctx.beginPath(); ctx.moveTo(x, 24); ctx.lineTo(x, h - 34); ctx.stroke(); }
    for (let y = 32; y < h - 34; y += 44) { ctx.beginPath(); ctx.moveTo(44, y); ctx.lineTo(w - 16, y); ctx.stroke(); }
    ctx.strokeStyle = "#CBD5E1";
    ctx.beginPath(); ctx.moveTo(44, h - 34); ctx.lineTo(w - 16, h - 34); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(44, 24); ctx.lineTo(44, h - 34); ctx.stroke();

    const plotW = w - 68, plotH = h - 70, ox = 44, oy = h - 34;
    const green = "#15803D", red = "#C84426", navy = "#13294B";

    function drawCurves(fnTrue, fnWrong, labelTrue, labelWrong, maxX = 2.0, maxY = 4.5) {
      ctx.strokeStyle = green; ctx.lineWidth = 2.8;
      ctx.beginPath();
      for (let i = 0; i <= 60; i++) {
        const x = (i / 60) * maxX;
        const px = ox + (x / maxX) * plotW;
        const py = oy - Math.min(1, Math.max(-0.05, fnTrue(x) / maxY)) * plotH;
        if (i === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
      }
      ctx.stroke();

      ctx.strokeStyle = red; ctx.setLineDash([6, 4]); ctx.lineWidth = 2.2;
      ctx.beginPath();
      for (let i = 0; i <= 60; i++) {
        const x = (i / 60) * maxX;
        const px = ox + (x / maxX) * plotW;
        const py = oy - Math.min(1, Math.max(-0.05, fnWrong(x) / maxY)) * plotH;
        if (i === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
      }
      ctx.stroke();
      ctx.setLineDash([]);

      const fontSz = w < 380 ? 10.5 : 12;
      ctx.font = `600 ${fontSz}px 'IBM Plex Mono', monospace`;
      ctx.fillStyle = green; ctx.fillText(`VALID: ${labelTrue}`, ox + 8, 36);
      ctx.fillStyle = red; ctx.fillText(`FALSE: ${labelWrong}`, ox + 8, 54);
    }

    if (ex.simKind === "kinematics_linear_vs_quad") {
      drawCurves((t) => val * t, (t) => t * t, `x = ${val.toFixed(1)}t (equal steps)`, "x = t² (1 ≠ 3)");
    } else if (ex.simKind === "quadratic_time_scale" || ex.simKind === "spring_quadratic" || ex.simKind === "work_kinetic") {
      drawCurves((u) => 0.5 * val * u * u, (u) => 0.5 * val * u, "quadratic 4× at 2u", "linear 2× assumption");
    } else if (ex.simKind === "stiffness_frequency") {
      drawCurves((k) => Math.sqrt(k * val), (k) => k * val, "ω ∝ √k (4k -> 2ω)", "ω ∝ k (4k -> 4ω)", 4.0, 5.0);
    } else if (ex.simKind === "series_capacitors") {
      // Comparative bar diagram for series C + C
      const barW = 70;
      const hEq = Math.min(plotH * 0.85, (val / 2) * 55);
      const hWrong = Math.min(plotH * 0.85, (val * 2) * 55);
      ctx.fillStyle = green; ctx.fillRect(ox + 90, oy - hEq, barW, hEq);
      ctx.fillStyle = red; ctx.fillRect(ox + 230, oy - hWrong, barW, hWrong);
      ctx.font = "600 12px 'IBM Plex Mono', monospace";
      ctx.fillStyle = green; ctx.fillText(`C_eq = C/2 = ${(val / 2).toFixed(2)}`, ox + 66, oy - hEq - 10);
      ctx.fillStyle = red; ctx.fillText(`Wrong: C+C = ${(val * 2).toFixed(2)}`, ox + 206, oy - hWrong - 10);
    } else if (ex.simKind === "lorentz_boost" || ex.simKind === "proper_time_cone") {
      // Spacetime Minkowski hyperbola t^2 - x^2 = 1 vs Euclidean circle t^2 + x^2 = 1
      const beta = Math.min(0.88, Math.max(0.1, val / 2.6));
      drawCurves(
        (x) => Math.sqrt(1 + x * x),
        (x) => Math.sqrt(Math.max(0, 4 - x * x)),
        w < 380 ? `t²−x²=τ² (β=${beta.toFixed(2)})` : `Minkowski t² − x² = τ² (β=${beta.toFixed(2)})`,
        w < 380 ? "Euclidean t²+x²=τ²" : "Euclidean t² + x² = τ²",
        2.0,
        2.6,
      );
    } else if (ex.simKind === "de_broglie") {
      drawCurves((p) => 2.2 / Math.max(0.35, p * val), (p) => 0.8 * p * val, "λ = h / p (halves at 2p)", "λ ∝ p (doubles at 2p)", 2.5, 4.5);
    } else if (ex.simKind === "harmonic_phase") {
      const th = val * Math.PI;
      drawCurves(
        (u) => 2.0,
        (u) => 2.0 * Math.cos(u * th) ** 2,
        `E = K + U = const (θ=${th.toFixed(2)} rad)`,
        "Assumed U = 0 at turnaround",
        1.5,
        3.2,
      );
    } else {
      // Force balance / 3rd law bar check
      const fNet = (2.8 - val).toFixed(2);
      const fSum = (2.8 + val).toFixed(2);
      ctx.fillStyle = green; ctx.fillRect(ox + 85, oy - 120, 68, 120);
      ctx.fillStyle = red; ctx.fillRect(ox + 225, oy - 175, 68, 175);
      ctx.font = "600 12px 'IBM Plex Mono', monospace";
      ctx.fillStyle = navy;
      ctx.fillText(`VALID signed balance: |Δ| = ${fNet} N`, ox + 36, 38);
      ctx.fillStyle = red;
      ctx.fillText(`FALSE unsigned sum: ${fSum} N`, ox + 36, 56);
    }
  }

  function formatInlineCode(text) {
    const parts = String(text).split(/`([^`]+)`/);
    const frag = document.createDocumentFragment();
    parts.forEach((p, idx) => {
      if (idx % 2 === 1) {
        const c = document.createElement("code");
        c.textContent = p;
        c.style.cssText = "font-size:12.5px;background:rgba(11,22,42,0.06);padding:1px 5px;border-radius:4px;";
        frag.appendChild(c);
      } else {
        frag.appendChild(document.createTextNode(p));
      }
    });
    return frag;
  }

  function renderActive() {
    const ex = currentExercise();
    if (!ex) return;
    const cfg = paramConfig(ex);
    visTitle.textContent = `${ex.no} · ${ex.title}`;
    courseBadge.textContent = ex.course;
    docEl.replaceChildren(formatInlineCode(ex.docstring));
    wrongDescEl.textContent = ex.wrongLabel;
    leanEl.textContent = ex.leanCode;
    wrongEl.textContent = ex.wrongCode;
    illLinesEl.textContent = `L${ex.illinoisLines[0]}–${ex.illinoisLines[1]}`;
    wrgLinesEl.textContent = ex.wrongLines ? `L${ex.wrongLines[0]}–${ex.wrongLines[1]}` : "";
    paramLabel.textContent = cfg.label;
    paramVal.textContent = `${parseFloat(slider.value).toFixed(2)} ${cfg.unit}`;
    drawExerciseCanvas();
  }

  filterBtns.forEach((btn) => {
    btn.addEventListener("click", () => {
      activeCourse = btn.dataset.course;
      filterBtns.forEach((b) => b.setAttribute("aria-pressed", String(b === btn)));
      renderList();
      renderActive();
    });
  });

  slider.addEventListener("input", () => {
    const cfg = paramConfig(currentExercise());
    paramVal.textContent = `${parseFloat(slider.value).toFixed(2)} ${cfg.unit}`;
    drawExerciseCanvas();
  });

  window.addEventListener("resize", () => {
    cSize = sizeLightHiDPI(canvas);
    drawExerciseCanvas();
  });

  renderList();
  renderActive();
  return {
    resize: () => {
      cSize = sizeLightHiDPI(canvas);
      drawExerciseCanvas();
    },
  };
}
