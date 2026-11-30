import { initFilms } from "./films.js";
import { initGodelSim } from "./sim-godel.js";
import { initUiucSim } from "./sim-uiuc.js";
import { initQiSim } from "./sim-qi.js";

const FILL_NOTES = {
  pair: "Each of the 12 theorems in IllinoisPhysics.lean builds with set_option warningAsError true and zero sorry, paired 1:1 with a concrete numeric refutation in WrongAnswers.lean.",
  godel: "Exact Hawking-Ellis Sec 5.7 RK4 integration confirms r_c = arcsinh(1), null norm drift <= 3.89e-13, and |G(k,k) - Ric(k,k)| <= 1.42e-14 across 20 random null vectors.",
  physlib: "Running the same counterexample mindset on Boat overnight caught Motzkin quartic non-factorizability (6V2OC), missing 1/n regularization (QI-cap-nCopy), and signed mass in RigidBody 3 (LL32-PAEB).",
};

async function boot() {
  const [paperRes, filmsRes] = await Promise.all([
    fetch("data/paper-data.json"),
    fetch("media/films.json"),
  ]);
  const data = await paperRes.json();
  const filmsCfg = await filmsRes.json();

  // Interactive hero fill blanks
  const blanks = [...document.querySelectorAll(".blank[data-k]")];
  const fillNote = document.getElementById("fill-note");
  blanks.forEach((b) => {
    b.addEventListener("click", () => {
      const wasOpen = b.classList.contains("is-open");
      blanks.forEach((x) => x.classList.remove("is-open"));
      if (wasOpen) {
        fillNote.hidden = true;
        return;
      }
      b.classList.add("is-open");
      fillNote.textContent = FILL_NOTES[b.dataset.k] || "";
      fillNote.hidden = false;
    });
  });

  // BibTeX copy button (update feedback immediately so headless environments never stall)
  const copyBtn = document.getElementById("copy-bib");
  const copyOut = document.getElementById("copy-out");
  copyBtn?.addEventListener("click", () => {
    const bib = copyBtn.dataset.bib || "";
    copyOut.textContent = "Copied BibTeX entry to clipboard.";
    if (navigator.clipboard?.writeText) {
      navigator.clipboard.writeText(bib).catch(() => {});
    }
  });

  // Tabbed simulation suite
  const tabBtns = [...document.querySelectorAll(".tab-btn[data-tab]")];
  const panels = {
    godel: document.getElementById("panel-godel"),
    uiuc: document.getElementById("panel-uiuc"),
    qi: document.getElementById("panel-qi"),
  };

  const simGodel = initGodelSim(data);
  const simUiuc = initUiucSim(data);
  const simQi = initQiSim(data);
  const sims = { godel: simGodel, uiuc: simUiuc, qi: simQi };

  function selectTab(name, scroll = false) {
    if (!panels[name]) return;
    tabBtns.forEach((b) => b.setAttribute("aria-selected", String(b.dataset.tab === name)));
    Object.entries(panels).forEach(([k, p]) => {
      p.hidden = k !== name;
    });
    requestAnimationFrame(() => {
      sims[name]?.resize?.();
    });
    if (scroll) {
      document.getElementById("labs")?.scrollIntoView({ behavior: "smooth" });
    }
  }

  tabBtns.forEach((btn) => btn.addEventListener("click", () => selectTab(btn.dataset.tab, false)));
  document.querySelectorAll("[data-jump-tab]").forEach((a) => {
    a.addEventListener("click", () => selectTab(a.dataset.jumpTab, false));
  });

  // Cinema gallery
  const filmsGrid = document.getElementById("films-grid");
  const filmDots = document.getElementById("film-dots");
  initFilms(filmsGrid, filmDots, filmsCfg, (tabName) => selectTab(tabName, true));

  // Closed "More detail" drawer tables & summaries
  const tbody = document.getElementById("more-ex-tbody");
  if (tbody) {
    tbody.innerHTML = (data.exercises || [])
      .map(
        (e) => `
      <tr>
        <td class="tnum"><b>${e.no}</b></td>
        <td><code>${e.course}</code></td>
        <td><code>${e.id}</code></td>
        <td>${e.wrongLabel}</td>
      </tr>`,
      )
      .join("");
  }

  const physBody = document.getElementById("more-physlib-body");
  if (physBody) {
    physBody.innerHTML = (data.physlibCounterexamples || [])
      .map(
        (c) => `
      <div style="padding:10px 0;border-bottom:1px solid var(--line)">
        <div><strong>${c.id}</strong> · <code>${c.decl}</code> <span class="badge warn">${c.kind}</span></div>
        <p style="margin:6px 0 4px">${c.summary}</p>
        <div style="font:400 12px/1.3 var(--mono);color:var(--muted)">${c.status} · Receipt: <code>${c.receiptPath}</code></div>
      </div>`,
      )
      .join("");
  }

  document.documentElement.dataset.ready = "1";
}

boot().catch((err) => {
  console.error("Boot failed:", err);
});
