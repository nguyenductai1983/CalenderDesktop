(() => {
  const invoke = window.__TAURI__?.core?.invoke;

  const COLOR_LABELS = {
    blue: "Công việc",
    red: "Quan trọng",
    purple: "Cuộc họp",
    green: "Cá nhân",
    amber: "Sự kiện",
  };

  const COLOR_HEX = {
    blue: "#2563eb",
    red: "#dc2626",
    purple: "#7c3aed",
    green: "#16a34a",
    amber: "#d97706",
  };

  const state = {
    activeView: "calendar",
    today: "",
    viewYear: new Date().getFullYear(),
    viewMonth: new Date().getMonth() + 1,
    selectedDate: "",
    selectedColor: "blue",
    editingNoteId: null,
    theme: "light",
  };

  // DOM refs
  const els = {
    tabCalendar: document.getElementById("tab-calendar"),
    tabArchive: document.getElementById("tab-archive"),
    viewCalendar: document.getElementById("view-calendar"),
    viewArchive: document.getElementById("view-archive"),
    badgeTotal: document.getElementById("badge-total-notes"),
    globalSearch: document.getElementById("global-search-input"),
    btnExport: document.getElementById("btn-export"),
    btnImport: document.getElementById("btn-import"),
    importFileInput: document.getElementById("import-file-input"),
    btnTheme: document.getElementById("btn-theme"),

    btnPrevMonth: document.getElementById("btn-prev-month"),
    btnNextMonth: document.getElementById("btn-next-month"),
    selectMonth: document.getElementById("select-month"),
    inputYear: document.getElementById("input-year"),
    btnToday: document.getElementById("btn-today"),
    calendarGrid: document.getElementById("calendar-grid"),

    detailWeekday: document.getElementById("detail-weekday"),
    detailSolar: document.getElementById("detail-solar"),
    detailTodayPill: document.getElementById("detail-today-pill"),
    detailLunarFull: document.getElementById("detail-lunar-full"),
    canchiDay: document.getElementById("canchi-day"),
    canchiMonth: document.getElementById("canchi-month"),
    canchiYear: document.getElementById("canchi-year"),
    detailHolidays: document.getElementById("detail-holidays"),

    dayNoteCount: document.getElementById("day-note-count"),
    dayNotesList: document.getElementById("day-notes-list"),
    btnNewNote: document.getElementById("btn-new-note"),

    noteForm: document.getElementById("note-form"),
    formModeTitle: document.getElementById("form-mode-title"),
    btnCancelEdit: document.getElementById("btn-cancel-edit"),
    noteId: document.getElementById("note-id"),
    noteTitle: document.getElementById("note-title"),
    noteContent: document.getElementById("note-content"),
    colorPicker: document.getElementById("color-picker"),
    noteLunarRecurring: document.getElementById("note-lunar-recurring"),
    notePinned: document.getElementById("note-pinned"),

    statTotal: document.getElementById("stat-total"),
    statPinned: document.getElementById("stat-pinned"),
    statLunar: document.getElementById("stat-lunar"),
    statDbPath: document.getElementById("stat-db-path"),
    archiveQuery: document.getElementById("archive-query"),
    archiveColor: document.getElementById("archive-color"),
    archiveMonth: document.getElementById("archive-month"),
    archiveYear: document.getElementById("archive-year"),
    archivePinnedOnly: document.getElementById("archive-pinned-only"),
    btnResetFilters: document.getElementById("btn-reset-filters"),
    archiveList: document.getElementById("archive-list"),

    toast: document.getElementById("toast"),
  };

  let toastTimer = null;
  function showToast(msg) {
    els.toast.textContent = msg;
    els.toast.classList.remove("hidden");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => els.toast.classList.add("hidden"), 3200);
  }

  function escapeHtml(str) {
    return String(str ?? "")
      .replaceAll("&", "&amp;")
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;")
      .replaceAll('"', "&quot;")
      .replaceAll("'", "&#39;");
  }

  function formatDisplayDate(isoDate) {
    if (!isoDate) return "--";
    const [y, m, d] = isoDate.split("-");
    return `${d}/${m}/${y}`;
  }

  function initMonthSelectors() {
    for (let m = 1; m <= 12; m++) {
      const opt1 = document.createElement("option");
      opt1.value = String(m);
      opt1.textContent = `Tháng ${m}`;
      els.selectMonth.appendChild(opt1);

      const opt2 = document.createElement("option");
      opt2.value = String(m);
      opt2.textContent = `Tháng ${m}`;
      els.archiveMonth.appendChild(opt2);
    }
  }

  function applyTheme(theme) {
    state.theme = theme === "dark" ? "dark" : "light";
    document.body.setAttribute("data-theme", state.theme);
    els.btnTheme.textContent = state.theme === "dark" ? "☀️" : "🌙";
  }

  function switchView(view) {
    state.activeView = view;
    const isCal = view === "calendar";
    els.viewCalendar.classList.toggle("hidden", !isCal);
    els.viewArchive.classList.toggle("hidden", isCal);
    els.tabCalendar.classList.toggle("active", isCal);
    els.tabArchive.classList.toggle("active", !isCal);

    if (!isCal) {
      loadArchiveNotes();
    }
  }

  function setFormColor(color) {
    state.selectedColor = COLOR_LABELS[color] ? color : "blue";
    els.colorPicker.querySelectorAll(".color-opt").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.color === state.selectedColor);
    });
  }

  function resetNoteForm(focusTitle = false) {
    state.editingNoteId = null;
    els.noteId.value = "";
    els.noteTitle.value = "";
    els.noteContent.value = "";
    els.noteLunarRecurring.checked = false;
    els.notePinned.checked = false;
    setFormColor("blue");
    els.formModeTitle.textContent = "Thêm ghi chú mới";
    els.btnCancelEdit.classList.add("hidden");
    if (focusTitle) els.noteTitle.focus();
  }

  function startEditNote(note) {
    state.editingNoteId = note.id;
    els.noteId.value = String(note.id);
    els.noteTitle.value = note.title;
    els.noteContent.value = note.content;
    els.noteLunarRecurring.checked = Boolean(note.is_lunar_recurring);
    els.notePinned.checked = Boolean(note.is_pinned);
    setFormColor(note.color_tag);
    els.formModeTitle.textContent = `Đang sửa ghi chú #${note.id}`;
    els.btnCancelEdit.classList.remove("hidden");
    els.noteTitle.focus();
  }

  async function refreshSummary() {
    const summary = await invoke("get_summary");
    els.badgeTotal.textContent = String(summary.total_notes);
    els.statTotal.textContent = String(summary.total_notes);
    els.statPinned.textContent = String(summary.pinned_notes);
    els.statLunar.textContent = String(summary.lunar_recurring_notes);
  }

  async function loadMonthGrid() {
    els.selectMonth.value = String(state.viewMonth);
    els.inputYear.value = String(state.viewYear);

    const grid = await invoke("get_month_grid", {
      year: state.viewYear,
      month: state.viewMonth,
    });

    els.calendarGrid.innerHTML = "";

    for (const day of grid.days) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "day-cell";
      if (!day.is_current_month) btn.classList.add("other-month");
      if (day.is_today) btn.classList.add("today");
      if (day.is_weekend) btn.classList.add("weekend");
      if (day.solar_date === state.selectedDate) btn.classList.add("selected");

      const isSpecialLunar = day.lunar.day === 1 || day.lunar.day === 15;
      const firstHoliday = day.holidays.length > 0 ? day.holidays[0].name : "";

      const dotsHtml = day.note_colors
        .map(
          (c) =>
            `<span class="note-dot" style="background:${COLOR_HEX[c] || COLOR_HEX.blue}"></span>`
        )
        .join("");

      btn.innerHTML = `
        <div>
          <div class="day-cell-top">
            <span class="solar-num">${day.solar_day}</span>
            <span class="lunar-num ${isSpecialLunar ? "special" : ""}">${escapeHtml(day.lunar_short)}</span>
          </div>
          ${firstHoliday ? `<div class="cell-holiday" title="${escapeHtml(firstHoliday)}">${escapeHtml(firstHoliday)}</div>` : ""}
        </div>
        <div class="day-cell-bottom">
          <div class="note-dots">${dotsHtml}</div>
          ${day.note_count > 0 ? `<span class="note-count-tag">${day.note_count}</span>` : ""}
        </div>
      `;

      btn.addEventListener("click", async () => {
        state.selectedDate = day.solar_date;
        if (!day.is_current_month) {
          state.viewYear = day.solar_year;
          state.viewMonth = day.solar_month;
          await loadMonthGrid();
        } else {
          els.calendarGrid.querySelectorAll(".day-cell.selected").forEach((el) =>
            el.classList.remove("selected")
          );
          btn.classList.add("selected");
        }
        resetNoteForm(false);
        await loadDayDetails(day.solar_date);
      });

      els.calendarGrid.appendChild(btn);
    }
  }

  async function loadDayDetails(solarDate) {
    const res = await invoke("get_day_details", { solarDate });
    const { day, notes } = res;

    els.detailWeekday.textContent = day.weekday_vi;
    els.detailSolar.textContent = formatDisplayDate(day.solar_date);
    els.detailTodayPill.classList.toggle("hidden", !day.is_today);
    els.detailLunarFull.textContent = `Âm lịch: ${day.lunar_full}`;
    els.canchiDay.textContent = `Ngày ${day.can_chi_day}`;
    els.canchiMonth.textContent = `Tháng ${day.can_chi_month}`;
    els.canchiYear.textContent = `Năm ${day.can_chi_year}`;

    if (day.holidays.length > 0) {
      els.detailHolidays.innerHTML = day.holidays
        .map((h) => `<span class="holiday-pill">${escapeHtml(h.name)}</span>`)
        .join("");
    } else {
      els.detailHolidays.innerHTML = "";
    }

    els.dayNoteCount.textContent = `(${notes.length})`;

    if (notes.length === 0) {
      els.dayNotesList.innerHTML = `<div class="empty-state">Chưa có ghi chú nào cho ngày này. Hãy thêm ghi chú bên dưới!</div>`;
      return;
    }

    els.dayNotesList.innerHTML = "";
    for (const note of notes) {
      const card = document.createElement("div");
      card.className = "note-item";
      card.dataset.color = note.color_tag;

      const lunarTag = note.is_lunar_recurring
        ? `<span class="meta-pill">🌙 Lặp Âm lịch (${note.lunar_day}/${note.lunar_month}${note.is_leap_month ? "N" : ""})</span>`
        : "";
      const pinTag = note.is_pinned ? `<span class="meta-pill">📌 Đã ghim</span>` : "";

      card.innerHTML = `
        <div class="note-item-top">
          <div class="note-item-title">${escapeHtml(note.title)}</div>
          <div class="note-item-actions">
            <button class="icon-action btn-pin" type="button" title="${note.is_pinned ? "Bỏ ghim" : "Ghim"}">📌</button>
            <button class="icon-action btn-edit" type="button" title="Chỉnh sửa">✏️</button>
            <button class="icon-action btn-delete" type="button" title="Xóa">🗑️</button>
          </div>
        </div>
        ${note.content ? `<div class="note-item-content">${escapeHtml(note.content)}</div>` : ""}
        <div class="note-item-meta">
          <span class="meta-pill">${escapeHtml(COLOR_LABELS[note.color_tag] || note.color_tag)}</span>
          ${pinTag}
          ${lunarTag}
        </div>
      `;

      card.querySelector(".btn-pin").addEventListener("click", async () => {
        await invoke("toggle_pin_note", { id: note.id });
        await reloadAll();
        showToast(note.is_pinned ? "Đã bỏ ghim ghi chú" : "Đã ghim ghi chú");
      });

      card.querySelector(".btn-edit").addEventListener("click", () => {
        startEditNote(note);
      });

      card.querySelector(".btn-delete").addEventListener("click", async () => {
        if (!window.confirm(`Bạn có chắc chắn muốn xóa ghi chú "${note.title}"?`)) return;
        await invoke("delete_note", { id: note.id });
        if (state.editingNoteId === note.id) resetNoteForm(false);
        await reloadAll();
        showToast("Đã xóa ghi chú");
      });

      els.dayNotesList.appendChild(card);
    }
  }

  async function loadArchiveNotes() {
    const yearVal = parseInt(els.archiveYear.value, 10);
    const monthVal = parseInt(els.archiveMonth.value, 10);

    const filter = {
      query: els.archiveQuery.value.trim() || null,
      color_tag: els.archiveColor.value === "all" ? null : els.archiveColor.value,
      year: Number.isFinite(yearVal) ? yearVal : null,
      month: Number.isFinite(monthVal) ? monthVal : null,
      pinned_only: els.archivePinnedOnly.checked,
    };

    const notes = await invoke("search_notes", { filter });

    if (notes.length === 0) {
      els.archiveList.innerHTML = `<div class="empty-state" style="grid-column:1/-1">Không tìm thấy ghi chú nào phù hợp với bộ lọc hiện tại.</div>`;
      return;
    }

    els.archiveList.innerHTML = "";
    for (const note of notes) {
      const card = document.createElement("article");
      card.className = "archive-card";
      card.dataset.color = note.color_tag;

      const lunarInfo =
        note.lunar_day && note.lunar_month
          ? `ÂL ${note.lunar_day}/${note.lunar_month}${note.is_leap_month ? "N" : ""}`
          : "";

      card.innerHTML = `
        <div class="note-item-top">
          <div class="note-item-title">${note.is_pinned ? "📌 " : ""}${escapeHtml(note.title)}</div>
          <div class="note-item-actions">
            <button class="icon-action btn-pin" type="button" title="Ghim / Bỏ ghim">📌</button>
            <button class="icon-action btn-delete" type="button" title="Xóa">🗑️</button>
          </div>
        </div>
        ${note.content ? `<div class="note-item-content">${escapeHtml(note.content)}</div>` : ""}
        <div class="note-item-meta">
          <span class="meta-pill">${escapeHtml(COLOR_LABELS[note.color_tag] || note.color_tag)}</span>
          ${note.is_lunar_recurring ? `<span class="meta-pill">🌙 Lặp Âm lịch</span>` : ""}
        </div>
        <div class="archive-card-footer">
          <span>📅 ${formatDisplayDate(note.solar_date)} ${lunarInfo ? `(${lunarInfo})` : ""}</span>
          <button class="btn-link btn-jump" type="button">Mở trên lịch →</button>
        </div>
      `;

      card.querySelector(".btn-jump").addEventListener("click", async () => {
        const [y, m] = note.solar_date.split("-").map(Number);
        state.viewYear = y;
        state.viewMonth = m;
        state.selectedDate = note.solar_date;
        switchView("calendar");
        await loadMonthGrid();
        await loadDayDetails(note.solar_date);
      });

      card.querySelector(".btn-pin").addEventListener("click", async () => {
        await invoke("toggle_pin_note", { id: note.id });
        await reloadAll();
      });

      card.querySelector(".btn-delete").addEventListener("click", async () => {
        if (!window.confirm(`Xóa ghi chú "${note.title}"?`)) return;
        await invoke("delete_note", { id: note.id });
        await reloadAll();
        showToast("Đã xóa ghi chú");
      });

      els.archiveList.appendChild(card);
    }
  }

  async function reloadAll() {
    await refreshSummary();
    await loadMonthGrid();
    if (state.selectedDate) {
      await loadDayDetails(state.selectedDate);
    }
    if (state.activeView === "archive") {
      await loadArchiveNotes();
    }
  }

  function bindEvents() {
    els.tabCalendar.addEventListener("click", () => switchView("calendar"));
    els.tabArchive.addEventListener("click", () => switchView("archive"));

    els.btnTheme.addEventListener("click", async () => {
      const next = state.theme === "dark" ? "light" : "dark";
      applyTheme(next);
      await invoke("set_theme", { theme: next });
    });

    els.btnPrevMonth.addEventListener("click", async () => {
      if (state.viewMonth === 1) {
        state.viewMonth = 12;
        state.viewYear -= 1;
      } else {
        state.viewMonth -= 1;
      }
      await loadMonthGrid();
    });

    els.btnNextMonth.addEventListener("click", async () => {
      if (state.viewMonth === 12) {
        state.viewMonth = 1;
        state.viewYear += 1;
      } else {
        state.viewMonth += 1;
      }
      await loadMonthGrid();
    });

    els.selectMonth.addEventListener("change", async () => {
      state.viewMonth = Number(els.selectMonth.value);
      await loadMonthGrid();
    });

    els.inputYear.addEventListener("change", async () => {
      const y = parseInt(els.inputYear.value, 10);
      if (y >= 1900 && y <= 2100) {
        state.viewYear = y;
        await loadMonthGrid();
      }
    });

    els.btnToday.addEventListener("click", async () => {
      const [y, m] = state.today.split("-").map(Number);
      state.viewYear = y;
      state.viewMonth = m;
      state.selectedDate = state.today;
      resetNoteForm(false);
      await loadMonthGrid();
      await loadDayDetails(state.today);
    });

    els.btnNewNote.addEventListener("click", () => resetNoteForm(true));
    els.btnCancelEdit.addEventListener("click", () => resetNoteForm(false));

    els.colorPicker.querySelectorAll(".color-opt").forEach((btn) => {
      btn.addEventListener("click", () => setFormColor(btn.dataset.color));
    });

    els.noteForm.addEventListener("submit", async (e) => {
      e.preventDefault();
      const title = els.noteTitle.value.trim();
      if (!title) {
        showToast("Vui lòng nhập tiêu đề ghi chú");
        els.noteTitle.focus();
        return;
      }

      try {
        if (state.editingNoteId !== null) {
          await invoke("update_note", {
            update: {
              id: state.editingNoteId,
              title,
              content: els.noteContent.value,
              solar_date: state.selectedDate,
              is_lunar_recurring: els.noteLunarRecurring.checked,
              color_tag: state.selectedColor,
              is_pinned: els.notePinned.checked,
            },
          });
          showToast("Đã cập nhật ghi chú");
        } else {
          await invoke("create_note", {
            draft: {
              title,
              content: els.noteContent.value,
              solar_date: state.selectedDate,
              is_lunar_recurring: els.noteLunarRecurring.checked,
              color_tag: state.selectedColor,
              is_pinned: els.notePinned.checked,
            },
          });
          showToast("Đã lưu ghi chú mới");
        }
        resetNoteForm(false);
        await reloadAll();
      } catch (err) {
        showToast(`Lỗi: ${err}`);
      }
    });

    // Global quick search -> jump to Archive view
    let searchDebounce = null;
    els.globalSearch.addEventListener("input", () => {
      els.archiveQuery.value = els.globalSearch.value;
      if (state.activeView !== "archive" && els.globalSearch.value.trim().length > 0) {
        switchView("archive");
      }
      clearTimeout(searchDebounce);
      searchDebounce = setTimeout(loadArchiveNotes, 180);
    });

    // Archive filters
    [els.archiveQuery, els.archiveColor, els.archiveMonth, els.archiveYear, els.archivePinnedOnly].forEach(
      (el) => {
        el.addEventListener("input", () => {
          clearTimeout(searchDebounce);
          searchDebounce = setTimeout(loadArchiveNotes, 150);
        });
        el.addEventListener("change", loadArchiveNotes);
      }
    );

    els.btnResetFilters.addEventListener("click", () => {
      els.archiveQuery.value = "";
      els.globalSearch.value = "";
      els.archiveColor.value = "all";
      els.archiveMonth.value = "";
      els.archiveYear.value = "";
      els.archivePinnedOnly.checked = false;
      loadArchiveNotes();
    });

    // Export Backup JSON
    els.btnExport.addEventListener("click", async () => {
      try {
        const res = await invoke("export_notes_backup");
        const blob = new Blob([res.json_content], { type: "application/json;charset=utf-8" });
        const url = URL.createObjectURL(blob);
        const a = document.createElement("a");
        a.href = url;
        a.download = `lich-viet-backup-${state.today}.json`;
        a.click();
        URL.revokeObjectURL(url);
        showToast(
          res.file_path
            ? `Đã sao lưu vào: ${res.file_path}`
            : "Đã xuất tệp sao lưu JSON thành công"
        );
      } catch (err) {
        showToast(`Lỗi sao lưu: ${err}`);
      }
    });

    // Import Backup JSON
    els.btnImport.addEventListener("click", () => {
      els.importFileInput.value = "";
      els.importFileInput.click();
    });

    els.importFileInput.addEventListener("change", async () => {
      const file = els.importFileInput.files?.[0];
      if (!file) return;
      try {
        const text = await file.text();
        const count = await invoke("import_notes_backup", {
          jsonContent: text,
          replaceExisting: false,
        });
        await reloadAll();
        showToast(`Đã khôi phục ${count} ghi chú từ tệp sao lưu`);
      } catch (err) {
        showToast(`Lỗi khôi phục: ${err}`);
      }
    });

    // Keyboard shortcuts
    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        els.globalSearch.focus();
      } else if (
        e.key.toLowerCase() === "t" &&
        !["INPUT", "TEXTAREA", "SELECT"].includes(document.activeElement?.tagName)
      ) {
        e.preventDefault();
        els.btnToday.click();
      }
    });
  }

  async function bootstrap() {
    initMonthSelectors();
    bindEvents();

    if (!invoke) {
      showToast("Vui lòng chạy ứng dụng qua môi trường Tauri Desktop.");
      return;
    }

    const info = await invoke("get_app_info");
    state.today = info.today;
    state.selectedDate = info.today;
    const [y, m] = info.today.split("-").map(Number);
    state.viewYear = y;
    state.viewMonth = m;
    els.statDbPath.textContent = info.db_path;
    applyTheme(info.theme);

    await reloadAll();
  }

  bootstrap();
})();
