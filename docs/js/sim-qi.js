/** Lab 3: QI-cap-nCopy Unnormalized 1/n Divergence Plot + Boat Empirical Compute Chart */

function sizeHiDPI(canvas) {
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

function h2(p) {
  if (p <= 0 || p >= 1) return 0;
  return -p * Math.log2(p) - (1 - p) * Math.log2(1 - p);
}

export function initQiSim(data) {
  const capCanvas = document.getElementById("q-cap-canvas");
  const empCanvas = document.getElementById("q-emp-canvas");
  const nSl = document.getElementById("q-n-slider");
  const pSl = document.getElementById("q-p-slider");
  const nOut = document.getElementById("q-n-out");
  const pOut = document.getElementById("q-p-out");
  const strategies = data.empiricalStrategies || [];

  let cSize = sizeHiDPI(capCanvas);
  let eSize = sizeHiDPI(empCanvas);

  function drawCapacity() {
    const { ctx, w, h } = cSize;
    const nCopies = parseInt(nSl.value, 10);
    const p = parseFloat(pSl.value);
    nOut.textContent = `n = ${nCopies} copies`;
    pOut.textContent = `p = ${p.toFixed(2)}`;

    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = "#081222";
    ctx.fillRect(0, 0, w, h);

    const padL = 42, padR = 16, padT = 26, padB = 34;
    const plotW = w - padL - padR, plotH = h - padT - padB;
    const maxN = 16, maxY = 12;
    const mx = (n) => padL + ((n - 1) / (maxN - 1)) * plotW;
    const my = (y) => h - padB - (Math.min(maxY, Math.max(0, y)) / maxY) * plotH;

    ctx.strokeStyle = "rgba(148,163,184,0.22)";
    ctx.lineWidth = 1;
    ctx.beginPath(); ctx.moveTo(padL, my(0)); ctx.lineTo(w - padR, my(0)); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(padL, padT); ctx.lineTo(padL, my(0)); ctx.stroke();

    // Vertical marker for active n
    ctx.strokeStyle = "rgba(56,189,248,0.35)";
    ctx.setLineDash([3, 3]);
    ctx.beginPath(); ctx.moveTo(mx(nCopies), padT); ctx.lineTo(mx(nCopies), my(0)); ctx.stroke();
    ctx.setLineDash([]);

    // 1) Buggy unnormalized RHS: n * ln(2)
    ctx.strokeStyle = "#F06A4B";
    ctx.lineWidth = 2.6;
    ctx.beginPath();
    for (let n = 1; n <= maxN; n++) {
      const y = n * Math.LN2;
      if (n === 1) ctx.moveTo(mx(n), my(y)); else ctx.lineTo(mx(n), my(y));
    }
    ctx.stroke();

    // 2) True identity qubit capacity = 1.000 bit
    ctx.strokeStyle = "#34D399";
    ctx.lineWidth = 2.4;
    ctx.beginPath();
    ctx.moveTo(mx(1), my(1.0));
    ctx.lineTo(mx(maxN), my(1.0));
    ctx.stroke();

    // 3) Erasure Q = max(0, 1 - 2p) and Depolarizing Hashing bound
    const qErasure = Math.max(0, 1 - 2 * p);
    const qDepol = p <= 0 ? 1 : Math.max(0, 1 - h2(1 - p) - p * Math.log2(3));
    ctx.strokeStyle = "#38BDF8";
    ctx.setLineDash([5, 3]);
    ctx.beginPath();
    ctx.moveTo(mx(1), my(qErasure));
    ctx.lineTo(mx(maxN), my(qErasure));
    ctx.stroke();
    ctx.setLineDash([]);

    const buggyVal = nCopies * Math.LN2;
    ctx.fillStyle = "#F06A4B";
    ctx.beginPath(); ctx.arc(mx(nCopies), my(buggyVal), 4.5, 0, Math.PI * 2); ctx.fill();

    ctx.font = "500 11.5px 'IBM Plex Mono', monospace";
    ctx.fillStyle = "#FCA5A5";
    ctx.fillText(`Unnormalized n·ln2 = ${buggyVal.toFixed(2)} -> ∞ (sSup = 0)`, padL + 8, padT + 12);
    ctx.fillStyle = "#6EE7B7";
    ctx.fillText("True Q(id) = 1.00 bit (needs 1 / (n·ln2))", padL + 8, my(1.0) - 8);
    ctx.fillStyle = "#7DD3FC";
    ctx.fillText(`Q_erasure(p=${p.toFixed(2)}) = ${qErasure.toFixed(2)} | Hash=${qDepol.toFixed(2)}`, padL + 8, h - 10);
  }

  function drawEmpirical() {
    const { ctx, w, h } = eSize;
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = "#FFFFFF";
    ctx.fillRect(0, 0, w, h);

    const padL = 16, padR = 16, padT = 18;
    const rowH = Math.floor((h - 32) / Math.max(1, strategies.length));
    strategies.forEach((s, i) => {
      const y = padT + i * rowH;
      const barY = y + 22;
      const maxBarW = w - padL - padR;
      const pct = Math.max(4, Math.min(100, s.efficiency || 10)) / 100;

      const shortLabels = {
        direct_physlib: ["Direct Physlib Targets", "6/6 real + 3 bugs"],
        p_lane_b2: ["P-Lane T1 B2 Annealing", "7/20 LJCR beats"],
        token_ladder: ["TOKEN_LADDER Routing", "0.42–0.69 Mtok/solve"],
        blind_fc_open: ["Blind FC Open Split", "0/12 new (31/32 known)"],
      };
      const [leftLbl, rightLbl] = shortLabels[s.id] || [s.label, s.outcome];

      ctx.font = "600 12px 'Inter', sans-serif";
      ctx.fillStyle = "#0B162A";
      ctx.fillText(leftLbl, padL, y + 14);

      ctx.font = "500 11px 'IBM Plex Mono', monospace";
      ctx.fillStyle = "#475569";
      const outcomeW = ctx.measureText(rightLbl).width;
      ctx.fillText(rightLbl, w - padR - outcomeW, y + 14);

      ctx.fillStyle = "#EEF2F7";
      ctx.fillRect(padL, barY, maxBarW, 14);

      ctx.fillStyle = i === 0 ? "#15803D" : i === 3 ? "#C84426" : "#13294B";
      ctx.fillRect(padL, barY, maxBarW * pct, 14);

      ctx.font = "400 11px 'IBM Plex Mono', monospace";
      ctx.fillStyle = "#64748B";
      ctx.fillText(s.metricText, padL, barY + 28);
    });
  }

  function render() {
    drawCapacity();
    drawEmpirical();
  }

  nSl.addEventListener("input", drawCapacity);
  pSl.addEventListener("input", drawCapacity);
  window.addEventListener("resize", () => {
    cSize = sizeHiDPI(capCanvas);
    eSize = sizeHiDPI(empCanvas);
    render();
  });

  render();
  return {
    resize: () => {
      cSize = sizeHiDPI(capCanvas);
      eSize = sizeHiDPI(empCanvas);
      render();
    },
  };
}
