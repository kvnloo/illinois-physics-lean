/** 3-Film cinema gallery + honest 60fps canvas stand-ins until @director MP4s land. */

export function initFilms(rootGrid, rootDots, filmsCfg, onJumpLab) {
  const films = filmsCfg.films || [];
  let active = 0;
  const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const animFns = [];

  rootGrid.innerHTML = films
    .map((f, i) => {
      const mediaHtml = f.src
        ? `<video src="${f.src}" poster="${f.poster || ""}" controls playsinline preload="metadata"></video>`
        : `<canvas data-film-canvas="${f.canvasKind}" width="480" height="270"></canvas>`;
      const badgeClass = f.src ? "film-badge live" : "film-badge";
      return `
        <figure class="film ${i === 0 ? "is-active" : ""}" data-i="${i}">
          <div class="film-frame">
            <span class="${badgeClass}">${f.status}</span>
            ${mediaHtml}
          </div>
          <figcaption class="film-cap">
            <span class="film-n tnum">${f.number} · ${f.duration}</span>
            <button class="film-pick" type="button" aria-pressed="${i === 0}">${f.title}</button>
            <span class="film-say">${f.summary}</span>
          </figcaption>
        </figure>`;
    })
    .join("");

  rootDots.innerHTML = films
    .map(
      (f, i) =>
        `<button type="button" data-i="${i}" aria-label="${f.number}: ${f.title}" aria-pressed="${i === 0}"></button>`,
    )
    .join("");

  const cards = [...rootGrid.querySelectorAll("figure.film")];
  const picks = [...rootGrid.querySelectorAll(".film-pick")];
  const dots = [...rootDots.querySelectorAll("button")];

  function select(idx) {
    if (!reduced && idx !== active) {
      rootGrid.classList.remove("is-swapped");
      void rootGrid.offsetWidth;
      rootGrid.classList.add("is-swapped");
    }
    active = idx;
    cards.forEach((c, i) => c.classList.toggle("is-active", i === idx));
    picks.forEach((p, i) => p.setAttribute("aria-pressed", String(i === idx)));
    dots.forEach((d, i) => d.setAttribute("aria-pressed", String(i === idx)));
    cards.forEach((c, i) => { if (i !== idx) c.querySelector("video")?.pause(); });
    if (window.matchMedia("(max-width: 900px)").matches) {
      const c = cards[idx];
      rootGrid.scrollTo({ left: c.offsetLeft - (rootGrid.clientWidth - c.clientWidth) / 2, behavior: reduced ? "auto" : "smooth" });
    }
  }

  picks.forEach((btn, i) => {
    btn.addEventListener("click", () => {
      select(i);
      if (films[i]?.jumpTab && onJumpLab) onJumpLab(films[i].jumpTab, false);
    });
  });
  dots.forEach((btn, i) => btn.addEventListener("click", () => select(i)));
  cards.forEach((c, i) => c.addEventListener("click", (e) => { if (i !== active && !e.target.closest("video")) select(i); }));
  rootGrid.addEventListener("scroll", () => {
    if (!window.matchMedia("(max-width: 900px)").matches) return;
    const mid = rootGrid.scrollLeft + rootGrid.clientWidth / 2;
    let best = 0, bd = 1e9;
    cards.forEach((c, i) => { const d = Math.abs(c.offsetLeft + c.clientWidth / 2 - mid); if (d < bd) { bd = d; best = i; } });
    if (best !== active) {
      active = best;
      cards.forEach((c, i) => c.classList.toggle("is-active", i === best));
      picks.forEach((p, i) => p.setAttribute("aria-pressed", String(i === best)));
      dots.forEach((d, i) => d.setAttribute("aria-pressed", String(i === best)));
    }
  }, { passive: true });

  // Animated physics preview canvases for film slots awaiting MP4s
  rootGrid.querySelectorAll("canvas[data-film-canvas]").forEach((cv) => {
    const kind = cv.dataset.filmCanvas;
    const ctx = cv.getContext("2d");
    // R5 RENDER: backing store is 2x (960x540) so the featured player stays crisp; drawing code keeps 480x270 logical units
    cv.width = 960; cv.height = 540;
    animFns.push((tSec) => {
      ctx.setTransform(2, 0, 0, 2, 0, 0);
      const w = 480, h = 270;
      ctx.clearRect(0, 0, w, h);
      const grad = ctx.createLinearGradient(0, 0, 0, h);
      grad.addColorStop(0, "#0A172D");
      grad.addColorStop(1, "#040914");
      ctx.fillStyle = grad;
      ctx.fillRect(0, 0, w, h);

      if (kind === "lean") {
        // Phase-space trajectories: valid x0 + vt (straight) vs false t^2 (parabola)
        ctx.strokeStyle = "rgba(148,163,184,0.2)";
        ctx.lineWidth = 1;
        ctx.beginPath(); ctx.moveTo(40, h - 42); ctx.lineTo(w - 28, h - 42); ctx.stroke();
        ctx.beginPath(); ctx.moveTo(40, 28); ctx.lineTo(40, h - 42); ctx.stroke();

        const prog = reduced ? 1 : (0.55 + 0.45 * Math.sin(tSec * 0.9) ** 2);
        const maxX = w - 76;
        // Correct linear law
        ctx.strokeStyle = "#34D399"; ctx.lineWidth = 3;
        ctx.beginPath();
        for (let i = 0; i <= 40 * prog; i++) {
          const u = i / 40;
          const px = 40 + u * maxX;
          const py = h - 42 - u * 145;
          if (i === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
        }
        ctx.stroke();
        // False quadratic drop-assumption trajectory
        ctx.strokeStyle = "#F06A4B"; ctx.setLineDash([6, 4]); ctx.lineWidth = 2.6;
        ctx.beginPath();
        for (let i = 0; i <= 40 * prog; i++) {
          const u = i / 40;
          const px = 40 + u * maxX;
          const py = h - 42 - (u * u) * 165;
          if (i === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
        }
        ctx.stroke();
        ctx.setLineDash([]);
        ctx.fillStyle = "#34D399"; ctx.font = "600 12px 'IBM Plex Mono', monospace";
        ctx.fillText("ACCEPTED: x(t) = x₀ + vt", 48, 66);
        ctx.fillStyle = "#F06A4B";
        ctx.fillText("REFUTED: x(t) = t² (1 ≠ 3)", 48, 86);
      } else if (kind === "godel") {
        // Rotating polar cone + photon teardrop
        const cx = w * 0.5, cy = h * 0.52, R = 74;
        ctx.strokeStyle = "rgba(240,106,75,0.55)"; ctx.setLineDash([5, 4]); ctx.lineWidth = 1.6;
        ctx.beginPath(); ctx.arc(cx, cy, R, 0, Math.PI * 2); ctx.stroke();
        ctx.setLineDash([]);
        for (let k = 0; k < 8; k++) {
          const ang = (k / 8) * Math.PI * 2 + (reduced ? 0 : tSec * 0.2);
          const ox = cx + R * Math.cos(ang), oy = cy + R * Math.sin(ang);
          ctx.fillStyle = "rgba(240,106,75,0.28)";
          ctx.beginPath(); ctx.moveTo(ox, oy);
          ctx.lineTo(ox + 26 * Math.cos(ang + 0.6), oy + 26 * Math.sin(ang + 0.6));
          ctx.lineTo(ox + 26 * Math.cos(ang - 0.1), oy + 26 * Math.sin(ang - 0.1));
          ctx.closePath(); ctx.fill();
        }
        // Teardrop photon dot
        const th = reduced ? 1.2 : (tSec * 1.4) % (Math.PI * 2);
        const rr = R * Math.abs(Math.sin(th));
        const px = cx + rr * Math.cos(th - Math.PI / 2) * 0.6;
        const py = cy - rr * Math.abs(Math.sin(th));
        ctx.fillStyle = "#38BDF8";
        ctx.beginPath(); ctx.arc(px, py + 24, 5.5, 0, Math.PI * 2); ctx.fill();
        ctx.fillStyle = "#E2E8F0"; ctx.font = "600 13px 'IBM Plex Mono', monospace";
        ctx.fillText("r_c = arcsinh(1) · CTC Horizon", 20, h - 18);
      } else {
        // Physlib 3-bug divergence bar / curve
        ctx.strokeStyle = "rgba(148,163,184,0.22)"; ctx.lineWidth = 1;
        ctx.beginPath(); ctx.moveTo(42, h - 42); ctx.lineTo(w - 28, h - 42); ctx.stroke();
        const animN = reduced ? 1 : (0.5 + 0.5 * Math.sin(tSec * 1.2) ** 2);
        ctx.strokeStyle = "#F06A4B"; ctx.lineWidth = 3;
        ctx.beginPath();
        for (let i = 0; i <= 10; i++) {
          const px = 42 + (i / 10) * (w - 86);
          const py = h - 42 - (i / 10) * 145 * animN;
          if (i === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
        }
        ctx.stroke();
        ctx.strokeStyle = "#34D399"; ctx.lineWidth = 2.6;
        ctx.beginPath(); ctx.moveTo(42, h - 102); ctx.lineTo(w - 44, h - 102); ctx.stroke();
        ctx.fillStyle = "#F06A4B"; ctx.font = "600 12px 'IBM Plex Mono', monospace";
        ctx.fillText("RHS n·ln(2) -> ∞ (sSup = 0!)", 48, 66);
        ctx.fillStyle = "#34D399";
        ctx.fillText("True Capacity Q = 1 bit", 48, h - 114);
      }
    });
  });

  function frame(now) {
    const tSec = now * 0.001;
    animFns.forEach((fn) => fn(tSec));
    if (!reduced) requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}
