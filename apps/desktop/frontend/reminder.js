(() => {
  const invoke = window.__TAURI__?.core?.invoke;
  const listen = window.__TAURI__?.event?.listen;

  const headingEl = document.getElementById("popup-heading");
  const subEl = document.getElementById("popup-sub");
  const listEl = document.getElementById("reminder-list");
  const btnDismissAll = document.getElementById("btn-dismiss-all");

  let lastChimeKey = "";

  function escapeHtml(text) {
    return String(text ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function formatDateVN(iso) {
    const parts = String(iso || "").split("-");
    if (parts.length !== 3) return iso;
    return `${parts[2]}/${parts[1]}/${parts[0]}`;
  }

  // Tạo 2 nốt chuông êm dịu bằng Web Audio API (offline 100%, không cần file mp3)
  function playGentleChime() {
    try {
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      if (!AudioCtx) return;
      const ctx = new AudioCtx();
      const now = ctx.currentTime;

      const notes = [
        { freq: 659.25, start: 0.0, dur: 0.26 },   // E5
        { freq: 880.0, start: 0.14, dur: 0.42 },   // A5
      ];
      for (const n of notes) {
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = "sine";
        osc.frequency.setValueAtTime(n.freq, now + n.start);
        gain.gain.setValueAtTime(0.0001, now + n.start);
        gain.gain.exponentialRampToValueAtTime(0.11, now + n.start + 0.025);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + n.start + n.dur);
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(now + n.start);
        osc.stop(now + n.start + n.dur + 0.03);
      }
      setTimeout(() => {
        ctx.close().catch(() => {});
      }, 900);
    } catch (_) {}
  }

  function renderPayload(payload) {
    if (!payload || !Array.isArray(payload.reminders) || payload.reminders.length === 0) {
      return;
    }

    document.body.dataset.theme = payload.theme === "dark" ? "dark" : "light";
    const count = payload.reminders.length;
    headingEl.textContent = payload.is_test
      ? "Thử thông báo nhắc nhở"
      : `Nhắc nhở lịch trình (${count})`;
    subEl.textContent = payload.is_test
      ? "Xem trước giao diện & âm thanh"
      : "Lịch Việt & Ghi chú";

    const chimeKey = payload.reminders
      .map((r) => `${r.note.id}:${r.occurrence_date}:${r.effective_time}`)
      .join("|");
    if (payload.sound_enabled && chimeKey !== lastChimeKey) {
      lastChimeKey = chimeKey;
      playGentleChime();
    }

    listEl.innerHTML = payload.reminders
      .map((item) => {
        const n = item.note;
        const whenText =
          item.days_until === 0
            ? `Hôm nay · ${item.effective_time}`
            : item.days_until === 1
              ? `Ngày mai (${formatDateVN(item.occurrence_date)})`
              : `Còn ${item.days_until} ngày (${formatDateVN(item.occurrence_date)})`;
        const whenClass = item.days_until === 0 ? "today" : "upcoming";
        const lunarBadge = n.is_lunar_recurring
          ? `<span class="rem-pill lunar">Âm lịch ${escapeHtml(item.lunar_label)}</span>`
          : "";
        const contentHtml = n.content
          ? `<div class="rem-content">${escapeHtml(n.content)}</div>`
          : "";

        return `
          <article class="reminder-item color-${escapeHtml(n.color_tag || "blue")}" data-id="${n.id}" data-occ="${escapeHtml(item.occurrence_date)}">
            <div class="rem-top">
              <div class="rem-badges">
                <span class="rem-pill ${whenClass}">${escapeHtml(whenText)}</span>
                ${lunarBadge}
              </div>
              <button type="button" class="rem-dismiss-x" data-action="dismiss" title="Ẩn hôm nay">×</button>
            </div>
            <div class="rem-title">${escapeHtml(n.title)}</div>
            ${contentHtml}
            <div class="rem-actions">
              <button type="button" class="rem-btn btn-done" data-action="done">✓ Đã xong</button>
              <button type="button" class="rem-btn" data-action="snooze-15">⏰ 15p</button>
              <button type="button" class="rem-btn" data-action="snooze-60">⏰ 1h</button>
              <button type="button" class="rem-btn btn-view" data-action="view">Mở xem</button>
            </div>
          </article>
        `;
      })
      .join("");
  }

  listEl.addEventListener("click", async (e) => {
    const btn = e.target.closest("button[data-action]");
    if (!btn || !invoke) return;
    const card = btn.closest(".reminder-item");
    if (!card) return;
    const noteId = Number(card.dataset.id);
    const occDate = card.dataset.occ;
    const action = btn.dataset.action;

    try {
      if (action === "done") {
        await invoke("complete_reminder_note", { noteId, occurrenceDate: occDate });
      } else if (action === "snooze-15") {
        await invoke("snooze_reminder", { noteId, minutes: 15 });
      } else if (action === "snooze-60") {
        await invoke("snooze_reminder", { noteId, minutes: 60 });
      } else if (action === "dismiss") {
        await invoke("dismiss_reminder", { noteId });
      } else if (action === "view") {
        await invoke("focus_note_date", { solarDate: occDate });
        await invoke("dismiss_reminder", { noteId });
      }
    } catch (_) {}
  });

  btnDismissAll.addEventListener("click", async () => {
    if (!invoke) return;
    try {
      await invoke("dismiss_all_reminders");
    } catch (_) {}
  });

  async function init() {
    if (listen) {
      await listen("reminder-data", (event) => {
        renderPayload(event.payload);
      });
    }
    if (invoke) {
      try {
        const data = await invoke("get_reminder_popup_data");
        if (data) renderPayload(data);
      } catch (_) {}
    }
  }

  init();
})();
