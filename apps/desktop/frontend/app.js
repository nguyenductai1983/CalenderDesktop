(() => {
  const invoke = window.__TAURI__?.core?.invoke;
  const listen = window.__TAURI__?.event?.listen;

  const ICONS = {
    sun: `<svg class="svg-icon" viewBox="0 0 24 24"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41"/></svg>`,
    moon: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M21 12.8A9 9 0 1 1 11.2 3 7 7 0 0 0 21 12.8Z"/></svg>`,
    lock: `<svg class="svg-icon" viewBox="0 0 24 24"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>`,
    unlock: `<svg class="svg-icon" viewBox="0 0 24 24"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 7.4-2"/></svg>`,
    pin: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M12 17v5M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16h14v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6a1 1 0 0 1 1-1h1V3H7v2h1a1 1 0 0 1 1 1Z"/></svg>`,
    check: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M20 6 9 17l-5-5"/></svg>`,
    edit: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M17 3a2.83 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/></svg>`,
    trash: `<svg class="svg-icon" viewBox="0 0 24 24"><path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></svg>`,
  };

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

  // 12 Con Giáp Việt Nam (Mão = Mèo, Sửu = Trâu) tương ứng (lunarYear + 8) % 12
  const ZODIAC_LIST = [
    { key: "01-ty", chi: "Tý", animal: "Chuột", file: "images/zodiac/01-ty.svg" },
    { key: "02-suu", chi: "Sửu", animal: "Trâu", file: "images/zodiac/02-suu.svg" },
    { key: "03-dan", chi: "Dần", animal: "Hổ", file: "images/zodiac/03-dan.svg" },
    { key: "04-mao", chi: "Mão", animal: "Mèo", file: "images/zodiac/04-mao.svg" },
    { key: "05-thin", chi: "Thìn", animal: "Rồng", file: "images/zodiac/05-thin.svg" },
    { key: "06-ty", chi: "Tỵ", animal: "Rắn", file: "images/zodiac/06-ty.svg" },
    { key: "07-ngo", chi: "Ngọ", animal: "Ngựa", file: "images/zodiac/07-ngo.svg" },
    { key: "08-mui", chi: "Mùi", animal: "Dê", file: "images/zodiac/08-mui.svg" },
    { key: "09-than", chi: "Thân", animal: "Khỉ", file: "images/zodiac/09-than.svg" },
    { key: "10-dau", chi: "Dậu", animal: "Gà", file: "images/zodiac/10-dau.svg" },
    { key: "11-tuat", chi: "Tuất", animal: "Chó", file: "images/zodiac/11-tuat.svg" },
    { key: "12-hoi", chi: "Hợi", animal: "Lợn", file: "images/zodiac/12-hoi.svg" },
  ];

  const state = {
    activeView: "calendar",
    today: "",
    viewYear: new Date().getFullYear(),
    viewMonth: new Date().getMonth() + 1,
    selectedDate: "",
    selectedColor: "blue",
    editingNoteId: null,
    editingNoteIsDone: false,
    theme: "light",
    weekStart: "mon",
    lowRamMode: false,
    pendingLowRamTarget: null,
    reminderSettings: {
      enabled: true,
      default_time: "08:00",
      sound_enabled: true,
      startup_popup: true,
    },
    pendingUpdate: null,
    currentLunarYear: new Date().getFullYear(),
    background: {
      bg_key: "auto",
      bg_opacity: 0.05,
      custom_data_url: null,
    },
    desktop: {
      mode: "window",
      opacity: 0.86,
      locked: false,
      autostart: false,
      show_notes_in_desktop: true,
    },
  };

  const els = {
    windowTopbar: document.getElementById("window-topbar"),
    desktopBar: document.getElementById("desktop-bar"),
    desktopDragHandle: document.getElementById("desktop-drag-handle"),
    desktopLockBadge: document.getElementById("desktop-lock-badge"),
    desktopLowRamBadge: document.getElementById("desktop-low-ram-badge"),
    desktopOpacitySlider: document.getElementById("desktop-opacity-slider"),
    btnDesktopNotes: document.getElementById("btn-desktop-notes"),
    btnDesktopLock: document.getElementById("btn-desktop-lock"),
    btnDesktopBg: document.getElementById("btn-desktop-bg"),
    btnDesktopTheme: document.getElementById("btn-desktop-theme"),
    btnToWindow: document.getElementById("btn-to-window"),
    btnHideTray: document.getElementById("btn-hide-tray"),
    btnToDesktop: document.getElementById("btn-to-desktop"),
    btnOpenBg: document.getElementById("btn-open-bg"),
    btnMoreMenu: document.getElementById("btn-more-menu"),
    moreMenuPopover: document.getElementById("more-menu-popover"),
    zodiacBgLayer: document.getElementById("zodiac-bg-layer"),
    bgModal: document.getElementById("bg-modal"),
    btnCloseBgModal: document.getElementById("btn-close-bg-modal"),
    bgOptAuto: document.getElementById("bg-opt-auto"),
    bgOptNone: document.getElementById("bg-opt-none"),
    btnUploadBg: document.getElementById("btn-upload-bg"),
    inputCustomBg: document.getElementById("input-custom-bg"),
    sliderBgOpacity: document.getElementById("slider-bg-opacity"),
    bgOpacityVal: document.getElementById("bg-opacity-val"),
    zodiacGrid: document.getElementById("zodiac-grid"),
    chkAutostart: document.getElementById("chk-autostart"),

    inputHolidayUrl: document.getElementById("input-holiday-url"),
    chkHolidayAutoSync: document.getElementById("chk-holiday-auto-sync"),
    btnSaveHolidayUrl: document.getElementById("btn-save-holiday-url"),
    btnSyncHolidays: document.getElementById("btn-sync-holidays"),
    btnImportHolidays: document.getElementById("btn-import-holidays"),
    importHolidaysFile: document.getElementById("import-holidays-file"),
    btnClearHolidayCache: document.getElementById("btn-clear-holiday-cache"),
    syncStatusText: document.getElementById("sync-status-text"),

    btnUpdatePill: document.getElementById("btn-update-pill"),
    updatePillLabel: document.getElementById("update-pill-label"),
    updateModal: document.getElementById("update-modal"),
    updateModalTitle: document.getElementById("update-modal-title"),
    updateModalSub: document.getElementById("update-modal-sub"),
    updateReleaseNotes: document.getElementById("update-release-notes"),
    btnCloseUpdateModal: document.getElementById("btn-close-update-modal"),
    btnInstallUpdate: document.getElementById("btn-install-update"),
    btnOpenRelease: document.getElementById("btn-open-release"),
    appVersionText: document.getElementById("app-version-text"),
    topbarVersion: document.getElementById("topbar-version"),
    btnCheckUpdate: document.getElementById("btn-check-update"),
    btnTopbarCheckUpdate: document.getElementById("btn-topbar-check-update"),
    btnMenuWhatsNew: document.getElementById("btn-menu-whats-new"),
    btnSettingsWhatsNew: document.getElementById("btn-settings-whats-new"),
    whatsNewModal: document.getElementById("whats-new-modal"),
    whatsNewBody: document.getElementById("whats-new-body"),
    whatsNewFooterVersion: document.getElementById("whats-new-footer-version"),
    btnCloseWhatsNew: document.getElementById("btn-close-whats-new"),
    btnWhatsNewOk: document.getElementById("btn-whats-new-ok"),
    btnWhatsNewCheckUpdate: document.getElementById("btn-whats-new-check-update"),
    btnMenuQuit: document.getElementById("btn-menu-quit"),

    brandHome: document.getElementById("brand-home"),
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
    btnWeekStart: document.getElementById("btn-week-start"),
    selectWeekStart: document.getElementById("select-week-start"),
    weekdaysRow: document.getElementById("weekdays-row"),
    btnToday: document.getElementById("btn-today"),
    calendarGrid: document.getElementById("calendar-grid"),

    detailDayBig: document.getElementById("detail-day-big"),
    detailWeekday: document.getElementById("detail-weekday"),
    detailSolar: document.getElementById("detail-solar"),
    detailLunarFull: document.getElementById("detail-lunar-full"),
    canchiDay: document.getElementById("canchi-day"),
    canchiMonth: document.getElementById("canchi-month"),
    canchiYear: document.getElementById("canchi-year"),
    almanacQualityBadge: document.getElementById("almanac-quality-badge"),
    almanacTrucChip: document.getElementById("almanac-truc-chip"),
    btnToggleAlmanac: document.getElementById("btn-toggle-almanac"),
    almanacDetails: document.getElementById("almanac-details"),
    almanacHours: document.getElementById("almanac-hours"),
    almanacDo: document.getElementById("almanac-do"),
    almanacAvoid: document.getElementById("almanac-avoid"),
    almanacWarnings: document.getElementById("almanac-warnings"),
    detailHolidays: document.getElementById("detail-holidays"),

    monthHolidaysTitle: document.getElementById("month-holidays-title"),
    monthHolidaysCount: document.getElementById("month-holidays-count"),
    btnToggleMonthHolidays: document.getElementById("btn-toggle-month-holidays"),
    monthHolidaysList: document.getElementById("month-holidays-list"),

    dayNoteCount: document.getElementById("day-note-count"),
    dayNotesList: document.getElementById("day-notes-list"),
    btnNewNote: document.getElementById("btn-new-note"),

    noteForm: document.getElementById("note-form"),
    noteFormBackdrop: document.getElementById("note-form-backdrop"),
    formModeTitle: document.getElementById("form-mode-title"),
    noteFormDateSub: document.getElementById("note-form-date-sub"),
    btnCancelEdit: document.getElementById("btn-cancel-edit"),
    btnCancelEditFooter: document.getElementById("btn-cancel-edit-footer"),
    noteId: document.getElementById("note-id"),
    noteDate: document.getElementById("note-date"),
    noteTitle: document.getElementById("note-title"),
    noteContent: document.getElementById("note-content"),
    colorPicker: document.getElementById("color-picker"),
    noteLunarRecurring: document.getElementById("note-lunar-recurring"),
    notePinned: document.getElementById("note-pinned"),
    noteReminderEnabled: document.getElementById("note-reminder-enabled"),
    noteReminderTime: document.getElementById("note-reminder-time"),
    noteRemindBefore: document.getElementById("note-remind-before"),

    chkRemEnabled: document.getElementById("chk-rem-enabled"),
    inputRemDefaultTime: document.getElementById("input-rem-default-time"),
    chkRemSound: document.getElementById("chk-rem-sound"),
    chkRemStartup: document.getElementById("chk-rem-startup"),
    btnTestReminder: document.getElementById("btn-test-reminder"),

    chkLowRam: document.getElementById("chk-low-ram"),
    lowRamStatusPill: document.getElementById("low-ram-status-pill"),
    lowRamModal: document.getElementById("low-ram-modal"),
    lowRamModalTitle: document.getElementById("low-ram-modal-title"),
    lowRamModalSub: document.getElementById("low-ram-modal-sub"),
    lowRamGuideList: document.getElementById("low-ram-guide-list"),
    btnCloseLowRamModal: document.getElementById("btn-close-low-ram-modal"),
    btnCancelLowRam: document.getElementById("btn-cancel-low-ram"),
    btnConfirmLowRam: document.getElementById("btn-confirm-low-ram"),

    statTotal: document.getElementById("stat-total"),
    statPinned: document.getElementById("stat-pinned"),
    statLunar: document.getElementById("stat-lunar"),
    statDbPath: document.getElementById("stat-db-path"),
    btnOpenDataFolder: document.getElementById("btn-open-data-folder"),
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

  function closeMoreMenu() {
    els.moreMenuPopover.classList.add("hidden");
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

  function zodiacForLunarYear(lunarYear) {
    const idx = ((lunarYear + 8) % 12 + 12) % 12;
    return ZODIAC_LIST[idx] || ZODIAC_LIST[0];
  }

  function renderZodiacBackground() {
    const bg = state.background;
    const opacity = Math.max(0.03, Math.min(1.0, Number(bg.bg_opacity) || 0.05));
    document.documentElement.style.setProperty("--bg-image-opacity", String(opacity));
    els.sliderBgOpacity.value = String(Math.round(opacity * 100));
    els.bgOpacityVal.textContent = `${Math.round(opacity * 100)}%`;

    let imageUrl = "";
    const isCustom = bg.bg_key === "custom" && Boolean(bg.custom_data_url);
    if (bg.bg_key === "none") {
      imageUrl = "";
    } else if (isCustom) {
      imageUrl = bg.custom_data_url;
    } else if (bg.bg_key === "auto") {
      imageUrl = zodiacForLunarYear(state.currentLunarYear).file;
    } else {
      const found = ZODIAC_LIST.find((z) => z.key === bg.bg_key);
      imageUrl = found ? found.file : "";
    }

    document.body.classList.toggle("has-custom-bg", isCustom);
    if (imageUrl) {
      els.zodiacBgLayer.style.backgroundImage = `url("${imageUrl}")`;
      document.body.classList.add("has-zodiac-bg");
    } else {
      els.zodiacBgLayer.style.backgroundImage = "none";
      document.body.classList.remove("has-zodiac-bg");
    }

    els.bgOptAuto.classList.toggle("active", bg.bg_key === "auto");
    els.bgOptNone.classList.toggle("active", bg.bg_key === "none");
    els.zodiacGrid.querySelectorAll(".zodiac-tile").forEach((tile) => {
      tile.classList.toggle("active", tile.dataset.bg === bg.bg_key);
    });
  }

  function initZodiacPickerGrid() {
    els.zodiacGrid.innerHTML = "";
    for (const z of ZODIAC_LIST) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "zodiac-tile";
      btn.dataset.bg = z.key;
      btn.innerHTML = `
        <div class="zodiac-thumb" style="background-image:url('${z.file}')"></div>
        <div class="zodiac-tile-footer">
          <span>${z.chi}</span>
          <span class="zodiac-tile-sub">${z.animal}</span>
        </div>
      `;
      btn.addEventListener("click", async () => {
        await saveBackground(z.key, state.background.bg_opacity, null);
        showToast(`Đã đổi hình nền: ${z.chi} (${z.animal})`);
      });
      els.zodiacGrid.appendChild(btn);
    }
  }

  async function saveBackground(bgKey, bgOpacity, customDataUrl) {
    const saved = await invoke("set_background_settings", {
      bgKey,
      bgOpacity,
      customDataUrl,
    });
    state.background = saved;
    renderZodiacBackground();
  }

  function applyTheme(theme) {
    state.theme = theme === "dark" ? "dark" : "light";
    document.body.setAttribute("data-theme", state.theme);
    const svg = state.theme === "dark" ? ICONS.sun : ICONS.moon;
    els.btnTheme.innerHTML = svg;
    els.btnDesktopTheme.innerHTML = svg;
  }

  function showUpdateBanner(info, openModalNow = false) {
    if (!info || !info.has_update) return;
    state.pendingUpdate = info;
    els.updatePillLabel.textContent = `Có bản mới v${info.latest_version}`;
    els.btnUpdatePill.classList.remove("hidden");

    els.updateModalTitle.textContent = `Phiên bản mới v${info.latest_version}`;
    if (info.is_portable_update) {
      els.updateModalSub.textContent = `Đang dùng v${info.current_version} · Bản Portable (tự cập nhật tại chỗ, không cần cài đặt)`;
      els.btnInstallUpdate.textContent = "Cập nhật tự động ngay";
    } else {
      els.updateModalSub.textContent = `Đang dùng v${info.current_version}${
        info.asset_name ? ` · Tệp cài đặt: ${info.asset_name}` : ""
      }`;
      els.btnInstallUpdate.textContent = "Tải & Cài đặt ngay";
    }
    els.updateReleaseNotes.textContent =
      (info.release_notes || "").trim() ||
      "Bản cập nhật mới đã sẵn sàng trên GitHub Releases. Toàn bộ dữ liệu ghi chú trong notes.db sẽ được giữ nguyên.";
    els.btnInstallUpdate.classList.toggle("hidden", !info.download_url);

    if (openModalNow) {
      els.updateModal.classList.remove("hidden");
    }
  }

  function applyHolidaySyncStatus(status) {
    if (!status) return;
    if (document.activeElement !== els.inputHolidayUrl) {
      els.inputHolidayUrl.value = status.url || "";
    }
    els.chkHolidayAutoSync.checked = Boolean(status.auto_sync);
    els.syncStatusText.classList.remove("sync-ok", "sync-err");

    if (status.last_error) {
      const cachedNote =
        status.cached_count > 0
          ? ` (vẫn giữ ${status.cached_count} quy tắc từ bản cache trước)`
          : " (đang dùng bộ lễ mặc định offline)";
      els.syncStatusText.textContent = `Lỗi đồng bộ gần nhất: ${status.last_error}${cachedNote}`;
      els.syncStatusText.classList.add("sync-err");
    } else if (status.cached_count > 0) {
      const src = status.source_name ? ` — ${status.source_name}` : "";
      const when = status.last_sync_at
        ? ` · Cập nhật lúc ${new Date(status.last_sync_at).toLocaleString("vi-VN")}`
        : "";
      els.syncStatusText.textContent = `Đã đồng bộ ${status.cached_count} ngày lễ bổ sung từ GitHub${src}${when}`;
      els.syncStatusText.classList.add("sync-ok");
    } else if (status.url) {
      els.syncStatusText.textContent =
        "Đã lưu URL GitHub. Nhấn 'Đồng bộ ngay' để tải dữ liệu ngày lễ bổ sung.";
    } else {
      els.syncStatusText.textContent =
        "Đang dùng bộ ngày lễ chuẩn Việt Nam tích hợp sẵn (offline 100%).";
    }
  }

  function applyDesktopState(desktop) {
    if (!desktop) return;
    state.desktop = { ...state.desktop, ...desktop };
    const isDesktop = state.desktop.mode === "desktop";

    document.body.setAttribute("data-mode", isDesktop ? "desktop" : "window");
    document.body.classList.toggle(
      "desktop-compact",
      isDesktop && !state.desktop.show_notes_in_desktop
    );

    els.windowTopbar.classList.toggle("hidden", isDesktop);
    els.desktopBar.classList.toggle("hidden", !isDesktop);

    document.documentElement.style.setProperty("--widget-alpha", String(state.desktop.opacity));
    document.body.classList.toggle("widget-clear", isDesktop && state.desktop.opacity < 0.2);
    els.desktopOpacitySlider.value = String(Math.round(state.desktop.opacity * 100));

    els.desktopDragHandle.classList.toggle("locked", state.desktop.locked);
    els.desktopLockBadge.classList.toggle("hidden", !state.desktop.locked);
    els.btnDesktopLock.innerHTML = state.desktop.locked ? ICONS.lock : ICONS.unlock;
    els.btnDesktopLock.title = state.desktop.locked
      ? "Đang khóa vị trí (nhấn để mở khóa kéo thả)"
      : "Đang mở khóa (nhấn để cố định vị trí)";

    els.btnDesktopNotes.textContent = state.desktop.show_notes_in_desktop
      ? "Ẩn ghi chú"
      : "Hiện ghi chú";

    els.chkAutostart.checked = Boolean(state.desktop.autostart);

    if (isDesktop && state.activeView !== "calendar") {
      switchView("calendar");
    }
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
    } else {
      // Giải phóng DOM danh sách lưu trữ khi quay về màn hình Lịch / Ghim nền để nhẹ RAM
      els.archiveList.innerHTML = "";
    }
  }

  function setFormColor(color) {
    state.selectedColor = COLOR_LABELS[color] ? color : "blue";
    els.colorPicker.querySelectorAll(".color-opt").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.color === state.selectedColor);
    });
  }

  function openNoteForm(focusTitle = true) {
    els.formModeTitle.textContent =
      state.editingNoteId !== null ? "Chỉnh sửa ghi chú" : "Thêm ghi chú mới";
    if (state.editingNoteId === null || !els.noteDate.value) {
      els.noteDate.value = state.selectedDate || state.today;
    }
    const activeDate = els.noteDate.value || state.selectedDate;
    const lunarText =
      activeDate === state.selectedDate ? els.detailLunarFull?.textContent?.trim() : "";
    const dateLabel = activeDate ? `Ngày ${formatDisplayDate(activeDate)}` : "";
    els.noteFormDateSub.textContent = lunarText ? `${dateLabel} · ${lunarText}` : dateLabel;
    els.noteForm.classList.remove("hidden");
    els.noteFormBackdrop.classList.remove("hidden");
    if (focusTitle) els.noteTitle.focus();
  }

  function syncNoteReminderInputs() {
    const enabled = Boolean(els.noteReminderEnabled.checked);
    els.noteReminderTime.disabled = !enabled;
    els.noteRemindBefore.disabled = !enabled;
  }

  function renderWeekdaysHeader() {
    const isSun = state.weekStart === "sun";
    const cols = isSun
      ? [
          { label: "CN", cls: "sunday" },
          { label: "T2", cls: "monday" },
          { label: "T3", cls: "" },
          { label: "T4", cls: "" },
          { label: "T5", cls: "" },
          { label: "T6", cls: "" },
          { label: "T7", cls: "saturday" },
        ]
      : [
          { label: "T2", cls: "monday" },
          { label: "T3", cls: "" },
          { label: "T4", cls: "" },
          { label: "T5", cls: "" },
          { label: "T6", cls: "" },
          { label: "T7", cls: "saturday" },
          { label: "CN", cls: "sunday" },
        ];

    if (els.weekdaysRow) {
      els.weekdaysRow.innerHTML = cols
        .map((c) => `<div${c.cls ? ` class="${c.cls}"` : ""}>${c.label}</div>`)
        .join("");
    }
    if (els.btnWeekStart) {
      els.btnWeekStart.textContent = isSun ? "CN → T7" : "T2 → CN";
    }
    if (els.selectWeekStart) {
      els.selectWeekStart.value = state.weekStart;
    }
  }

  async function applyWeekStartChange(next) {
    const normalized = next === "sun" ? "sun" : "mon";
    try {
      const saved = await invoke("set_week_start", { weekStart: normalized });
      state.weekStart = saved === "sun" ? "sun" : "mon";
      renderWeekdaysHeader();
      await loadMonthGrid();
      showToast(
        state.weekStart === "sun"
          ? "Đã đổi đầu tuần: Chủ Nhật → Thứ 7 (CN–T7)"
          : "Đã đổi đầu tuần: Thứ 2 → Chủ Nhật (T2–CN)"
      );
    } catch (err) {
      showToast(`Không thể đổi ngày đầu tuần: ${err}`);
    }
  }

  function applyLowRamMode(enabled) {
    state.lowRamMode = Boolean(enabled);
    document.body.classList.toggle("low-ram-mode", state.lowRamMode);
    if (els.chkLowRam) {
      els.chkLowRam.checked = state.lowRamMode;
    }
    if (els.lowRamStatusPill) {
      els.lowRamStatusPill.textContent = state.lowRamMode
        ? "Đang bật · Tiết kiệm RAM"
        : "Mặc định · Đầy đủ hiệu ứng";
      els.lowRamStatusPill.classList.toggle("active", state.lowRamMode);
    }
    if (els.desktopLowRamBadge) {
      els.desktopLowRamBadge.classList.toggle("hidden", !state.lowRamMode);
    }
  }

  function applyReminderSettings(settings) {
    if (!settings) return;
    state.reminderSettings = { ...state.reminderSettings, ...settings };
    els.chkRemEnabled.checked = Boolean(state.reminderSettings.enabled);
    els.inputRemDefaultTime.value = state.reminderSettings.default_time || "08:00";
    els.chkRemSound.checked = Boolean(state.reminderSettings.sound_enabled);
    els.chkRemStartup.checked = Boolean(state.reminderSettings.startup_popup);
  }

  function formatReminderBadge(note) {
    if (!note.reminder_enabled) return "";
    const parts = [];
    if (note.reminder_time) {
      parts.push(note.reminder_time);
    }
    if (note.remind_before_days > 0) {
      parts.push(`trước ${note.remind_before_days} ngày`);
    }
    const label = parts.length > 0 ? `Nhắc ${parts.join(" · ")}` : "Nhắc trong ngày";
    return `<span class="meta-pill reminder-pill">${escapeHtml(label)}</span>`;
  }

  function closeNoteForm() {
    state.editingNoteId = null;
    state.editingNoteIsDone = false;
    els.noteId.value = "";
    els.noteDate.value = state.selectedDate || state.today;
    els.noteTitle.value = "";
    els.noteContent.value = "";
    els.noteLunarRecurring.checked = false;
    els.notePinned.checked = false;
    els.noteReminderEnabled.checked = true;
    els.noteReminderTime.value = "";
    els.noteRemindBefore.value = "0";
    syncNoteReminderInputs();
    setFormColor("blue");
    els.formModeTitle.textContent = "Thêm ghi chú mới";
    els.noteForm.classList.add("hidden");
    els.noteFormBackdrop.classList.add("hidden");
  }

  function startEditNote(note) {
    state.editingNoteId = note.id;
    state.editingNoteIsDone = Boolean(note.is_done);
    els.noteId.value = String(note.id);
    els.noteDate.value = note.solar_date || state.selectedDate || state.today;
    els.noteTitle.value = note.title;
    els.noteContent.value = note.content;
    els.noteLunarRecurring.checked = Boolean(note.is_lunar_recurring);
    els.notePinned.checked = Boolean(note.is_pinned);
    els.noteReminderEnabled.checked = note.reminder_enabled !== false;
    els.noteReminderTime.value = note.reminder_time || "";
    els.noteRemindBefore.value = String(note.remind_before_days || 0);
    syncNoteReminderInputs();
    setFormColor(note.color_tag);
    els.formModeTitle.textContent = `Chỉnh sửa ghi chú`;
    openNoteForm(true);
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

    const midDay = grid.days.find((d) => d.is_current_month && d.solar_day === 15) || grid.days[15];
    if (midDay && midDay.lunar && midDay.lunar.year !== state.currentLunarYear) {
      state.currentLunarYear = midDay.lunar.year;
      if (state.background.bg_key === "auto") {
        renderZodiacBackground();
      }
    }

    els.calendarGrid.innerHTML = "";

    for (const day of grid.days) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "day-cell";
      if (!day.is_current_month) btn.classList.add("other-month");
      if (day.is_today) btn.classList.add("today");
      if (day.weekday_vi === "Thứ Hai") btn.classList.add("monday");
      else if (day.weekday_vi === "Thứ Bảy") btn.classList.add("saturday");
      else if (day.weekday_vi === "Chủ Nhật") btn.classList.add("sunday");
      if (day.solar_date === state.selectedDate) btn.classList.add("selected");

      const isSpecialLunar = day.lunar.day === 1 || day.lunar.day === 15;
      const hasPublicHoliday = day.holidays.some((h) => h.kind === "public_holiday");
      if (hasPublicHoliday) btn.classList.add("public-holiday");

      const primaryHoliday =
        day.holidays.find((h) => h.kind === "public_holiday") ||
        day.holidays.find((h) => h.kind === "company") ||
        (day.holidays.length > 0 ? day.holidays[0] : null);

      const holidayClass =
        primaryHoliday?.kind === "company"
          ? "company"
          : primaryHoliday?.kind === "traditional"
          ? "traditional"
          : "";

      const allHolidayNames = day.holidays.map((h) => h.name).join(" • ");

      const dotsHtml = day.note_colors
        .map(
          (c) =>
            `<span class="note-dot" style="background:${COLOR_HEX[c] || COLOR_HEX.blue}"></span>`
        )
        .join("");

      const hdDotHtml = day.almanac?.is_hoang_dao
        ? `<span class="hd-dot hd-good" title="${escapeHtml(day.almanac.quality_label)}"></span>`
        : day.almanac?.quality === "bad"
        ? `<span class="hd-dot hd-bad" title="${escapeHtml(day.almanac.quality_label)}"></span>`
        : "";

      btn.innerHTML = `
        <div class="day-cell-center">
          <span class="solar-num">${day.solar_day}</span>
          <span class="lunar-wrap">
            ${hdDotHtml}
            <span class="lunar-num ${isSpecialLunar ? "special" : ""}">${escapeHtml(day.lunar_short)}</span>
          </span>
        </div>
        <div class="cell-bottom-stack">
          ${
            primaryHoliday
              ? `<div class="cell-holiday-tag ${holidayClass}" title="${escapeHtml(allHolidayNames)}">${escapeHtml(primaryHoliday.name)}</div>`
              : ""
          }
          ${
            day.note_count > 0
              ? `<div class="day-cell-bottom"><div class="note-dots">${dotsHtml}</div><span class="note-count-tag">${day.note_count}</span></div>`
              : ""
          }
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
        closeNoteForm();
        await loadDayDetails(day.solar_date);
      });

      btn.addEventListener("dblclick", async () => {
        openNoteForm(true);
      });

      els.calendarGrid.appendChild(btn);
    }

    renderMonthHolidays(grid);
  }

  function renderMonthHolidays(grid) {
    const items = [];
    for (const day of grid.days) {
      if (!day.is_current_month || !day.holidays || day.holidays.length === 0) continue;
      for (const h of day.holidays) {
        items.push({ day, holiday: h });
      }
    }

    els.monthHolidaysTitle.innerHTML = `Ngày lễ tháng ${grid.month} <span class="count-muted">(${items.length})</span>`;

    if (items.length === 0) {
      els.monthHolidaysList.innerHTML = `<div class="sync-status-text">Không có ngày lễ đặc biệt trong tháng ${grid.month}.</div>`;
      return;
    }

    els.monthHolidaysList.innerHTML = "";
    for (const { day, holiday } of items) {
      const row = document.createElement("button");
      row.type = "button";
      row.className = "month-holiday-item";
      row.title = `${formatDisplayDate(day.solar_date)} — ${holiday.name}`;
      const dateCls =
        holiday.kind === "public_holiday"
          ? "public"
          : holiday.kind === "company"
          ? "company"
          : "";
      const dd = String(day.solar_day).padStart(2, "0");
      const mm = String(day.solar_month).padStart(2, "0");
      row.innerHTML = `
        <span class="month-holiday-date ${dateCls}">${dd}/${mm}</span>
        <span class="month-holiday-name">${escapeHtml(holiday.name)}</span>
      `;
      row.addEventListener("click", async () => {
        state.selectedDate = day.solar_date;
        els.calendarGrid.querySelectorAll(".day-cell.selected").forEach((el) =>
          el.classList.remove("selected")
        );
        await loadMonthGrid();
        closeNoteForm();
        await loadDayDetails(day.solar_date);
      });
      els.monthHolidaysList.appendChild(row);
    }
  }

  async function loadDayDetails(solarDate) {
    const res = await invoke("get_day_details", { solarDate });
    const { day, notes } = res;

    els.detailDayBig.textContent = String(day.solar_day).padStart(2, "0");
    els.detailDayBig.classList.remove("monday", "saturday");
    const isPubHol = day.holidays.some((h) => h.kind === "public_holiday");
    if (!isPubHol && day.weekday_vi === "Thứ Hai") els.detailDayBig.classList.add("monday");
    else if (!isPubHol && day.weekday_vi === "Thứ Bảy") els.detailDayBig.classList.add("saturday");

    els.detailWeekday.textContent = day.is_today
      ? `${day.weekday_vi} • HÔM NAY`
      : day.weekday_vi;
    els.detailWeekday.classList.remove("saturday", "sunday");
    if (day.weekday_vi === "Thứ Bảy") els.detailWeekday.classList.add("saturday");
    else if (day.weekday_vi === "Chủ Nhật" || isPubHol) els.detailWeekday.classList.add("sunday");

    els.detailSolar.textContent = `Tháng ${day.solar_month}, ${day.solar_year}`;
    els.detailLunarFull.textContent = `Âm lịch: ${day.lunar_full}`;
    els.canchiDay.textContent = `Ngày ${day.can_chi_day}`;
    els.canchiMonth.textContent = `Tháng ${day.can_chi_month}`;
    els.canchiYear.textContent = `Năm ${day.can_chi_year}`;

    if (day.almanac) {
      const alm = day.almanac;
      els.almanacQualityBadge.className = `almanac-badge ${alm.quality}`;
      els.almanacQualityBadge.textContent =
        alm.quality === "good" ? `★ ${alm.quality_label}` : alm.quality_label;
      els.almanacTrucChip.textContent = alm.truc_name;
      els.almanacHours.innerHTML = alm.hoang_dao_hours
        .map((h) => `<span class="hour-pill">${escapeHtml(h)}</span>`)
        .join("");
      els.almanacDo.textContent = alm.should_do;
      els.almanacAvoid.textContent = alm.should_avoid;
      els.almanacWarnings.innerHTML = (alm.special_warnings || [])
        .map((w) => `<span class="warning-pill">Lưu ý: ${escapeHtml(w)}</span>`)
        .join("");
    }

    if (day.holidays.length > 0) {
      els.detailHolidays.innerHTML = day.holidays
        .map((h) => {
          if (h.kind === "public_holiday") {
            return `<span class="holiday-pill holiday-public">Nghỉ lễ: ${escapeHtml(h.name)}</span>`;
          }
          if (h.kind === "company") {
            return `<span class="holiday-pill holiday-company">Công ty: ${escapeHtml(h.name)}</span>`;
          }
          return `<span class="holiday-pill holiday-trad">${escapeHtml(h.name)}</span>`;
        })
        .join("");
    } else {
      els.detailHolidays.innerHTML = "";
    }

    els.dayNoteCount.textContent = `(${notes.length})`;

    if (notes.length === 0) {
      els.dayNotesList.innerHTML = `<div class="empty-state">Chưa có ghi chú cho ngày này.<br/>Nhấn <strong>+ Thêm ghi chú</strong> hoặc nhấp đúp vào ngày để tạo mới.</div>`;
      return;
    }

    els.dayNotesList.innerHTML = "";
    for (const note of notes) {
      const card = document.createElement("div");
      card.className = "note-item";
      if (note.is_done) card.classList.add("is-done");
      card.dataset.color = note.color_tag;

      const lunarTag = note.is_lunar_recurring
        ? `<span class="meta-pill">Lặp ÂL ${note.lunar_day}/${note.lunar_month}${note.is_leap_month ? "N" : ""}</span>`
        : "";
      const pinTag = note.is_pinned ? `<span class="meta-pill">Đã ghim</span>` : "";
      const doneTag = note.is_done ? `<span class="meta-pill done-pill">Đã xong</span>` : "";
      const reminderTag = note.is_done ? "" : formatReminderBadge(note);

      card.innerHTML = `
        <div class="note-item-top">
          <div class="note-item-title">${escapeHtml(note.title)}</div>
          <div class="note-item-actions">
            <button class="icon-action btn-done-toggle ${note.is_done ? "active" : ""}" type="button" title="${note.is_done ? "Đánh dấu chưa xong" : "Đánh dấu đã xong"}">${ICONS.check}</button>
            <button class="icon-action btn-pin" type="button" title="${note.is_pinned ? "Bỏ ghim" : "Ghim"}">${ICONS.pin}</button>
            <button class="icon-action btn-edit" type="button" title="Chỉnh sửa">${ICONS.edit}</button>
            <button class="icon-action btn-delete" type="button" title="Xóa">${ICONS.trash}</button>
          </div>
        </div>
        ${note.content ? `<div class="note-item-content">${escapeHtml(note.content)}</div>` : ""}
        <div class="note-item-meta">
          <span class="meta-pill">${escapeHtml(COLOR_LABELS[note.color_tag] || note.color_tag)}</span>
          ${doneTag}
          ${reminderTag}
          ${pinTag}
          ${lunarTag}
        </div>
      `;

      card.querySelector(".btn-done-toggle").addEventListener("click", async () => {
        await invoke("toggle_done_note", { id: note.id });
        await reloadAll();
        showToast(note.is_done ? "Đã mở lại ghi chú" : "Đã đánh dấu hoàn thành");
      });

      card.querySelector(".btn-pin").addEventListener("click", async () => {
        await invoke("toggle_pin_note", { id: note.id });
        await reloadAll();
        showToast(note.is_pinned ? "Đã bỏ ghim ghi chú" : "Đã ghim ghi chú");
      });

      card.querySelector(".btn-edit").addEventListener("click", () => startEditNote(note));

      card.querySelector(".btn-delete").addEventListener("click", async () => {
        if (!window.confirm(`Bạn có chắc chắn muốn xóa ghi chú "${note.title}"?`)) return;
        await invoke("delete_note", { id: note.id });
        if (state.editingNoteId === note.id) closeNoteForm();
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
      if (note.is_done) card.classList.add("is-done");
      card.dataset.color = note.color_tag;

      const lunarInfo =
        note.lunar_day && note.lunar_month
          ? `ÂL ${note.lunar_day}/${note.lunar_month}${note.is_leap_month ? "N" : ""}`
          : "";

      card.innerHTML = `
        <div class="note-item-top">
          <div class="note-item-title">${escapeHtml(note.title)}</div>
          <div class="note-item-actions">
            <button class="icon-action btn-done-toggle ${note.is_done ? "active" : ""}" type="button" title="${note.is_done ? "Mở lại" : "Đã xong"}">${ICONS.check}</button>
            <button class="icon-action btn-pin" type="button" title="Ghim / Bỏ ghim">${ICONS.pin}</button>
            <button class="icon-action btn-delete" type="button" title="Xóa">${ICONS.trash}</button>
          </div>
        </div>
        ${note.content ? `<div class="note-item-content">${escapeHtml(note.content)}</div>` : ""}
        <div class="note-item-meta">
          <span class="meta-pill">${escapeHtml(COLOR_LABELS[note.color_tag] || note.color_tag)}</span>
          ${note.is_done ? `<span class="meta-pill done-pill">Đã xong</span>` : formatReminderBadge(note)}
          ${note.is_pinned ? `<span class="meta-pill">Đã ghim</span>` : ""}
          ${note.is_lunar_recurring ? `<span class="meta-pill">Lặp Âm lịch</span>` : ""}
        </div>
        <div class="archive-card-footer">
          <span>${formatDisplayDate(note.solar_date)} ${lunarInfo ? `(${lunarInfo})` : ""}</span>
          <button class="btn-link btn-jump" type="button">Mở trên lịch →</button>
        </div>
      `;

      card.querySelector(".btn-done-toggle").addEventListener("click", async () => {
        await invoke("toggle_done_note", { id: note.id });
        await reloadAll();
      });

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

  async function toggleTheme() {
    const next = state.theme === "dark" ? "light" : "dark";
    applyTheme(next);
    await invoke("set_theme", { theme: next });
  }

  function bindEvents() {
    els.tabCalendar.addEventListener("click", () => switchView("calendar"));
    els.tabArchive.addEventListener("click", () => {
      switchView(state.activeView === "archive" ? "calendar" : "archive");
    });
    if (els.brandHome) {
      els.brandHome.addEventListener("click", (e) => {
        if (e.target.closest("button")) return;
        switchView("calendar");
      });
    }

    els.btnTheme.addEventListener("click", toggleTheme);
    els.btnDesktopTheme.addEventListener("click", toggleTheme);

    // Popover menu
    els.btnMoreMenu.addEventListener("click", (e) => {
      e.stopPropagation();
      els.moreMenuPopover.classList.toggle("hidden");
    });
    document.addEventListener("click", (e) => {
      if (!els.moreMenuPopover.contains(e.target) && e.target !== els.btnMoreMenu) {
        closeMoreMenu();
      }
    });

    // 12 Zodiac background modal (Lazy-load 12 SVG chỉ khi mở modal và giải phóng DOM khi đóng để tiết kiệm RAM)
    const openBgModal = () => {
      closeMoreMenu();
      if (state.lowRamMode) {
        showToast("Đang bật Chế độ Tiết kiệm RAM nên hình nền tạm ẩn — tắt trong ⚙ Cài đặt để dùng lại.");
        return;
      }
      initZodiacPickerGrid();
      renderZodiacBackground();
      els.bgModal.classList.remove("hidden");
    };
    const closeBgModal = () => {
      els.bgModal.classList.add("hidden");
      els.zodiacGrid.innerHTML = "";
    };

    els.btnOpenBg.addEventListener("click", openBgModal);
    els.btnDesktopBg.addEventListener("click", openBgModal);
    els.btnCloseBgModal.addEventListener("click", closeBgModal);
    els.bgModal.addEventListener("click", (e) => {
      if (e.target === els.bgModal) closeBgModal();
    });

    els.bgOptAuto.addEventListener("click", async () => {
      await saveBackground("auto", state.background.bg_opacity, null);
      const z = zodiacForLunarYear(state.currentLunarYear);
      showToast(`Tự động theo năm Âm lịch (${z.chi} - ${z.animal})`);
    });

    els.bgOptNone.addEventListener("click", async () => {
      await saveBackground("none", state.background.bg_opacity, null);
      showToast("Đã tắt hình nền");
    });

    els.btnUploadBg.addEventListener("click", () => {
      els.inputCustomBg.value = "";
      els.inputCustomBg.click();
    });

    els.inputCustomBg.addEventListener("change", () => {
      const file = els.inputCustomBg.files?.[0];
      if (!file) return;
      if (file.size > 4 * 1024 * 1024) {
        showToast("Vui lòng chọn ảnh có dung lượng dưới 4 MB");
        return;
      }
      const reader = new FileReader();
      reader.onload = async () => {
        try {
          const dataUrl = String(reader.result || "");
          await saveBackground("custom", state.background.bg_opacity, dataUrl);
          showToast(`Đã áp dụng hình nền riêng: ${file.name}`);
        } catch (err) {
          showToast(`Lỗi lưu ảnh nền: ${err}`);
        }
      };
      reader.readAsDataURL(file);
    });

    let bgOpacityTimer = null;
    els.sliderBgOpacity.addEventListener("input", () => {
      const val = Math.max(0.03, Math.min(1.0, Number(els.sliderBgOpacity.value) / 100));
      state.background.bg_opacity = val;
      document.documentElement.style.setProperty("--bg-image-opacity", String(val));
      els.bgOpacityVal.textContent = `${Math.round(val * 100)}%`;
      clearTimeout(bgOpacityTimer);
      bgOpacityTimer = setTimeout(async () => {
        await saveBackground(state.background.bg_key, val, null);
      }, 150);
    });

    // Dual-mode controls
    els.btnToDesktop.addEventListener("click", async () => {
      closeMoreMenu();
      const updated = await invoke("set_window_mode", { mode: "desktop" });
      applyDesktopState(updated);
      showToast("Đã ghim lịch trên màn hình nền Desktop");
    });

    els.btnToWindow.addEventListener("click", async () => {
      const updated = await invoke("set_window_mode", { mode: "window" });
      applyDesktopState(updated);
    });

    els.btnHideTray.addEventListener("click", async () => {
      await invoke("hide_to_tray");
    });

    els.desktopDragHandle.addEventListener("mousedown", async (e) => {
      if (e.button !== 0 || state.desktop.locked) return;
      await invoke("start_window_drag");
    });

    let opacityDebounce = null;
    els.desktopOpacitySlider.addEventListener("input", () => {
      const val = Math.max(0.01, Math.min(1.0, Number(els.desktopOpacitySlider.value) / 100));
      document.documentElement.style.setProperty("--widget-alpha", String(val));
      document.body.classList.toggle("widget-clear", val < 0.2);
      clearTimeout(opacityDebounce);
      opacityDebounce = setTimeout(async () => {
        const updated = await invoke("set_desktop_opacity", { opacity: val });
        state.desktop.opacity = updated.opacity;
      }, 150);
    });

    els.btnDesktopLock.addEventListener("click", async () => {
      const next = !state.desktop.locked;
      const updated = await invoke("set_desktop_locked", { locked: next });
      applyDesktopState(updated);
      showToast(next ? "Đã khóa vị trí trên màn hình nền" : "Đã mở khóa — có thể kéo thả di chuyển");
    });

    els.btnDesktopNotes.addEventListener("click", async () => {
      const next = !state.desktop.show_notes_in_desktop;
      const updated = await invoke("set_desktop_show_notes", { show: next });
      applyDesktopState(updated);
    });

    els.chkAutostart.addEventListener("change", async () => {
      try {
        const updated = await invoke("set_autostart", { enabled: els.chkAutostart.checked });
        applyDesktopState(updated);
        showToast(
          updated.autostart
            ? "Đã bật tự khởi động cùng Windows"
            : "Đã tắt tự khởi động cùng Windows"
        );
      } catch (err) {
        els.chkAutostart.checked = state.desktop.autostart;
        showToast(`Lỗi thiết lập khởi động: ${err}`);
      }
    });

    // Hybrid GitHub Holiday Sync controls
    els.btnSaveHolidayUrl.addEventListener("click", async () => {
      try {
        const status = await invoke("save_holiday_sync_config", {
          url: els.inputHolidayUrl.value.trim(),
          autoSync: els.chkHolidayAutoSync.checked,
        });
        applyHolidaySyncStatus(status);
        showToast("Đã lưu cấu hình đồng bộ ngày lễ GitHub");
      } catch (err) {
        showToast(`Lỗi lưu cấu hình: ${err}`);
      }
    });

    els.chkHolidayAutoSync.addEventListener("change", async () => {
      try {
        const status = await invoke("save_holiday_sync_config", {
          url: els.inputHolidayUrl.value.trim(),
          autoSync: els.chkHolidayAutoSync.checked,
        });
        applyHolidaySyncStatus(status);
      } catch (err) {
        showToast(`Lỗi lưu cấu hình: ${err}`);
      }
    });

    els.btnSyncHolidays.addEventListener("click", async () => {
      const urlVal = els.inputHolidayUrl.value.trim();
      if (!urlVal) {
        showToast("Vui lòng nhập URL tệp holidays.json trên GitHub trước");
        els.inputHolidayUrl.focus();
        return;
      }
      els.btnSyncHolidays.disabled = true;
      els.btnSyncHolidays.textContent = "Đang đồng bộ...";
      try {
        const status = await invoke("sync_holidays_now", { url: urlVal });
        applyHolidaySyncStatus(status);
        await reloadAll();
        showToast(`Đã đồng bộ ${status.cached_count} quy tắc ngày lễ từ GitHub`);
      } catch (err) {
        showToast(`Không thể đồng bộ: ${err}`);
      } finally {
        els.btnSyncHolidays.disabled = false;
        els.btnSyncHolidays.textContent = "Đồng bộ ngay";
      }
    });

    els.btnImportHolidays.addEventListener("click", () => {
      els.importHolidaysFile.value = "";
      els.importHolidaysFile.click();
    });

    els.importHolidaysFile.addEventListener("change", async () => {
      const file = els.importHolidaysFile.files?.[0];
      if (!file) return;
      try {
        const text = await file.text();
        const status = await invoke("import_holidays_json", { jsonContent: text });
        applyHolidaySyncStatus(status);
        await reloadAll();
        showToast(`Đã cập nhật ${status.cached_count} quy tắc ngày lễ từ tệp ${file.name}`);
      } catch (err) {
        showToast(`Lỗi nhập tệp ngày lễ: ${err}`);
      }
    });

    els.btnClearHolidayCache.addEventListener("click", async () => {
      try {
        const status = await invoke("clear_holiday_cache");
        applyHolidaySyncStatus(status);
        await reloadAll();
        showToast("Đã xóa cache ngày lễ remote — đang dùng bộ lễ mặc định");
      } catch (err) {
        showToast(`Lỗi: ${err}`);
      }
    });

    // GitHub Releases Update Checker & Modal
    const closeUpdateModal = () => els.updateModal.classList.add("hidden");

    els.btnUpdatePill.addEventListener("click", () => {
      if (state.pendingUpdate) {
        els.updateModal.classList.remove("hidden");
      }
    });
    els.btnCloseUpdateModal.addEventListener("click", closeUpdateModal);
    els.updateModal.addEventListener("click", (e) => {
      if (e.target === els.updateModal) closeUpdateModal();
    });

    async function runManualUpdateCheck() {
      closeMoreMenu();
      els.btnCheckUpdate.disabled = true;
      els.btnCheckUpdate.textContent = "Đang kiểm tra...";
      showToast("Đang kiểm tra phiên bản mới trên GitHub...");
      try {
        const info = await invoke("check_app_update");
        if (info.has_update) {
          showUpdateBanner(info, true);
          showToast(`Đã tìm thấy phiên bản mới v${info.latest_version}!`);
        } else {
          showToast(`Bạn đang dùng phiên bản mới nhất (v${info.current_version}).`);
        }
      } catch (err) {
        showToast(`Không kiểm tra được cập nhật: ${err}`);
      } finally {
        els.btnCheckUpdate.disabled = false;
        els.btnCheckUpdate.textContent = "Kiểm tra cập nhật ứng dụng";
      }
    }

    els.btnCheckUpdate.addEventListener("click", runManualUpdateCheck);
    els.btnTopbarCheckUpdate.addEventListener("click", runManualUpdateCheck);

    // What's New / Changelog Modal
    let cachedChangelogHtml = null;

    function formatInlineMd(raw) {
      let safe = escapeHtml(raw);
      safe = safe.replace(/`([^`]+)`/g, "<code>$1</code>");
      safe = safe.replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
      safe = safe.replace(/\*([^*]+)\*/g, "<em>$1</em>");
      return safe;
    }

    function renderChangelogMarkdown(md) {
      const lines = String(md || "").split(/\r?\n/);
      const releases = [];
      let current = null;
      let currentSection = null;

      for (const line of lines) {
        const trimmed = line.trim();
        if (!trimmed || trimmed === "---" || trimmed.startsWith("# ")) continue;

        const h2 = trimmed.match(/^##\s+\[([^\]]+)\]\s*(?:-\s*(.*))?$/);
        if (h2) {
          current = { version: h2[1], meta: (h2[2] || "").trim(), sections: [] };
          currentSection = null;
          releases.push(current);
          continue;
        }
        if (!current) continue;

        const h3 = trimmed.match(/^###\s+(.*)$/);
        if (h3) {
          currentSection = { title: h3[1].trim(), items: [] };
          current.sections.push(currentSection);
          continue;
        }

        const bullet = trimmed.match(/^-\s+(.*)$/);
        if (bullet) {
          if (!currentSection) {
            currentSection = { title: "", items: [] };
            current.sections.push(currentSection);
          }
          currentSection.items.push(bullet[1]);
        }
      }

      if (releases.length === 0) {
        return `<div class="empty-state">Chưa có nội dung nhật ký cập nhật.</div>`;
      }

      return releases
        .map((rel, idx) => {
          const isLatest = idx === 0;
          const dateText = rel.meta.replace(/\*.*?\*/g, "").trim();
          const sectionsHtml = rel.sections
            .map((sec) => {
              const titleHtml = sec.title
                ? `<div class="wn-section-title">${formatInlineMd(sec.title)}</div>`
                : "";
              const itemsHtml = sec.items
                .map((it) => `<li>${formatInlineMd(it)}</li>`)
                .join("");
              return `${titleHtml}<ul class="wn-list">${itemsHtml}</ul>`;
            })
            .join("");

          return `
            <article class="wn-release ${isLatest ? "latest" : ""}">
              <div class="wn-release-head">
                <div class="wn-ver-group">
                  <span class="wn-ver-tag">${escapeHtml(rel.version)}</span>
                  ${isLatest ? `<span class="wn-latest-tag">Mới nhất</span>` : ""}
                </div>
                ${dateText ? `<span class="wn-date">${escapeHtml(dateText)}</span>` : ""}
              </div>
              ${sectionsHtml}
            </article>
          `;
        })
        .join("");
    }

    async function openWhatsNewModal() {
      closeMoreMenu();
      if (!cachedChangelogHtml) {
        try {
          const md = await invoke("get_changelog");
          cachedChangelogHtml = renderChangelogMarkdown(md);
        } catch (err) {
          cachedChangelogHtml = `<div class="empty-state">Không tải được nhật ký cập nhật: ${escapeHtml(err)}</div>`;
        }
      }
      els.whatsNewBody.innerHTML = cachedChangelogHtml;
      els.whatsNewModal.classList.remove("hidden");
      try {
        await invoke("mark_whats_new_seen");
      } catch (_) {}
    }

    const closeWhatsNewModal = () => {
      els.whatsNewModal.classList.add("hidden");
      els.whatsNewBody.innerHTML = "";
    };

    els.topbarVersion.addEventListener("click", openWhatsNewModal);
    els.btnMenuWhatsNew.addEventListener("click", openWhatsNewModal);
    els.btnSettingsWhatsNew.addEventListener("click", openWhatsNewModal);
    els.btnCloseWhatsNew.addEventListener("click", closeWhatsNewModal);
    els.btnWhatsNewOk.addEventListener("click", closeWhatsNewModal);
    els.whatsNewModal.addEventListener("click", (e) => {
      if (e.target === els.whatsNewModal) closeWhatsNewModal();
    });
    els.btnWhatsNewCheckUpdate.addEventListener("click", async () => {
      closeWhatsNewModal();
      await runManualUpdateCheck();
    });

    els.btnMenuQuit.addEventListener("click", async () => {
      closeMoreMenu();
      await invoke("quit_app");
    });

    els.btnInstallUpdate.addEventListener("click", async () => {
      const upd = state.pendingUpdate;
      if (!upd?.download_url) return;
      const isPortable = Boolean(upd.is_portable_update);
      els.btnInstallUpdate.disabled = true;
      els.btnInstallUpdate.textContent = isPortable ? "Đang tải bản mới..." : "Đang tải...";
      try {
        const result = await invoke("download_and_install_update", {
          downloadUrl: upd.download_url,
          assetName: upd.asset_name || `LichVietNotes-v${upd.latest_version}.exe`,
          isPortable,
        });
        if (String(result || "").startsWith("portable:")) {
          showToast("Đã tải xong — ứng dụng sẽ tự cập nhật tại chỗ và khởi động lại ngay...");
        } else {
          showToast(`Đã tải xong (${result}) — đang tự đóng ứng dụng để mở bộ cài đặt...`);
        }
        closeUpdateModal();
      } catch (err) {
        showToast(`Lỗi tải bản cập nhật: ${err}`);
      } finally {
        els.btnInstallUpdate.disabled = false;
        els.btnInstallUpdate.textContent = isPortable
          ? "Cập nhật tự động ngay"
          : "Tải & Cài đặt ngay";
      }
    });

    els.btnOpenRelease.addEventListener("click", async () => {
      const url = state.pendingUpdate?.release_url;
      if (!url) return;
      try {
        await invoke("open_external_url", { url });
      } catch (err) {
        showToast(`Không mở được trình duyệt: ${err}`);
      }
    });

    // Month nav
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
      closeNoteForm();
      await loadMonthGrid();
      await loadDayDetails(state.today);
    });

    if (els.btnWeekStart) {
      els.btnWeekStart.addEventListener("click", () => {
        applyWeekStartChange(state.weekStart === "sun" ? "mon" : "sun");
      });
    }
    if (els.selectWeekStart) {
      els.selectWeekStart.addEventListener("change", () => {
        applyWeekStartChange(els.selectWeekStart.value);
      });
    }

    els.btnNewNote.addEventListener("click", () => {
      closeNoteForm();
      openNoteForm(true);
    });
    els.btnCancelEdit.addEventListener("click", closeNoteForm);
    els.btnCancelEditFooter.addEventListener("click", closeNoteForm);
    els.noteFormBackdrop.addEventListener("click", (e) => {
      if (e.target === els.noteFormBackdrop) closeNoteForm();
    });

    els.btnToggleAlmanac.addEventListener("click", () => {
      const isHidden = els.almanacDetails.classList.toggle("hidden");
      els.btnToggleAlmanac.textContent = isHidden ? "Giờ tốt ▾" : "Thu gọn ▴";
    });

    els.btnToggleMonthHolidays.addEventListener("click", () => {
      const isHidden = els.monthHolidaysList.classList.toggle("hidden");
      els.btnToggleMonthHolidays.textContent = isHidden ? "Mở rộng ▾" : "Thu gọn ▴";
    });

    els.colorPicker.querySelectorAll(".color-opt").forEach((btn) => {
      btn.addEventListener("click", () => setFormColor(btn.dataset.color));
    });

    els.noteReminderEnabled.addEventListener("change", syncNoteReminderInputs);

    async function persistReminderSettings() {
      try {
        const saved = await invoke("save_reminder_settings", {
          settings: {
            enabled: els.chkRemEnabled.checked,
            default_time: els.inputRemDefaultTime.value || "08:00",
            sound_enabled: els.chkRemSound.checked,
            startup_popup: els.chkRemStartup.checked,
          },
        });
        applyReminderSettings(saved);
        showToast("Đã lưu cài đặt nhắc nhở");
      } catch (err) {
        showToast(`Lỗi lưu cài đặt nhắc nhở: ${err}`);
      }
    }

    [els.chkRemEnabled, els.inputRemDefaultTime, els.chkRemSound, els.chkRemStartup].forEach(
      (el) => el.addEventListener("change", persistReminderSettings)
    );

    els.btnTestReminder.addEventListener("click", async () => {
      try {
        await invoke("test_reminder_popup");
      } catch (err) {
        showToast(`Không thể mở thông báo thử nghiệm: ${err}`);
      }
    });

    // Low-RAM mode guidance dialog & 1-click restart
    function closeLowRamModal() {
      state.pendingLowRamTarget = null;
      els.lowRamModal.classList.add("hidden");
      els.chkLowRam.checked = state.lowRamMode;
    }

    function openLowRamModal(targetEnabled) {
      state.pendingLowRamTarget = targetEnabled;
      if (targetEnabled) {
        els.lowRamModalTitle.textContent = "Bật Chế độ Tiết kiệm RAM?";
        els.lowRamModalSub.textContent = "Ứng dụng sẽ tự đóng và khởi động lại ngay để giải phóng tiến trình GPU";
        els.lowRamGuideList.innerHTML = `
          <li><strong>Tắt hoàn toàn WebView2 GPU Process:</strong> giúp giảm thêm khoảng <strong>40–80 MB RAM</strong>, rất mượt cho máy 4–8 GB RAM.</li>
          <li><strong>Tắt hình nền &amp; hiệu ứng trong suốt:</strong> chế độ Ghim nền sẽ hiển thị <strong>nền đặc (Sáng/Tối)</strong> sắc nét thay vì nhìn xuyên qua hình nền Windows.</li>
          <li><strong>Giữ nguyên 100% tính năng &amp; dữ liệu:</strong> lịch Âm–Dương, Hoàng Đạo, ghi chú, nhắc nhở và sao lưu vẫn hoạt động đầy đủ.</li>
          <li>Bạn có thể tắt lại chế độ này bất cứ lúc nào trong <strong>⚙ Cài đặt</strong>.</li>
        `;
        els.btnConfirmLowRam.textContent = "Bật & Khởi động lại ngay";
      } else {
        els.lowRamModalTitle.textContent = "Tắt Chế độ Tiết kiệm RAM?";
        els.lowRamModalSub.textContent = "Ứng dụng sẽ tự khởi động lại để khôi phục giao diện trong suốt & hình nền";
        els.lowRamGuideList.innerHTML = `
          <li><strong>Khôi phục độ trong suốt 1%–100%</strong> cho chế độ Ghim nền Desktop Widget.</li>
          <li><strong>Bật lại hình nền 12 Con Giáp</strong> và hiệu ứng chuyển cảnh mượt mà.</li>
          <li>Mức tiêu thụ RAM sẽ cao hơn nhẹ do kích hoạt lại lớp đồ họa trong suốt của Windows.</li>
        `;
        els.btnConfirmLowRam.textContent = "Khôi phục & Khởi động lại ngay";
      }
      els.lowRamModal.classList.remove("hidden");
    }

    els.chkLowRam.addEventListener("change", () => {
      const target = Boolean(els.chkLowRam.checked);
      if (target === state.lowRamMode) return;
      openLowRamModal(target);
    });
    els.btnCloseLowRamModal.addEventListener("click", closeLowRamModal);
    els.btnCancelLowRam.addEventListener("click", closeLowRamModal);
    els.lowRamModal.addEventListener("click", (e) => {
      if (e.target === els.lowRamModal) closeLowRamModal();
    });
    els.btnConfirmLowRam.addEventListener("click", async () => {
      if (state.pendingLowRamTarget === null) return;
      const target = state.pendingLowRamTarget;
      els.btnConfirmLowRam.disabled = true;
      els.btnConfirmLowRam.textContent = "Đang khởi động lại...";
      try {
        await invoke("set_low_ram_mode", { enabled: target, restartNow: true });
        showToast("Đã lưu cài đặt — ứng dụng đang tự khởi động lại...");
      } catch (err) {
        showToast(`Lỗi chuyển chế độ Tiết kiệm RAM: ${err}`);
        els.btnConfirmLowRam.disabled = false;
        closeLowRamModal();
      }
    });

    els.btnOpenDataFolder.addEventListener("click", async () => {
      try {
        await invoke("open_data_folder");
      } catch (err) {
        showToast(`Không thể mở thư mục dữ liệu: ${err}`);
      }
    });

    els.noteDate.addEventListener("change", () => {
      if (els.noteDate.value) {
        els.noteFormDateSub.textContent = `Ngày ${formatDisplayDate(els.noteDate.value)}`;
      }
    });

    els.noteForm.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
        e.preventDefault();
        els.noteForm.requestSubmit();
      }
    });

    let isSavingNote = false;
    els.noteForm.addEventListener("submit", async (e) => {
      e.preventDefault();
      if (isSavingNote) return;

      const title = els.noteTitle.value.trim();
      if (!title) {
        showToast("Vui lòng nhập tiêu đề ghi chú");
        els.noteTitle.focus();
        return;
      }

      const targetDate = (els.noteDate.value || state.selectedDate || state.today || "").trim();
      if (!/^\d{4}-\d{2}-\d{2}$/.test(targetDate)) {
        showToast("Ngày ghi chú không hợp lệ — vui lòng chọn lại ngày");
        els.noteDate.focus();
        return;
      }

      const reminderEnabled = els.noteReminderEnabled.checked;
      const reminderTime = reminderEnabled && els.noteReminderTime.value ? els.noteReminderTime.value : null;
      const remindBeforeDays = reminderEnabled ? parseInt(els.noteRemindBefore.value, 10) || 0 : 0;
      const movedDate = targetDate !== state.selectedDate;

      const saveBtn = document.getElementById("btn-save-note");
      isSavingNote = true;
      if (saveBtn) {
        saveBtn.disabled = true;
        saveBtn.textContent = "Đang lưu...";
      }

      try {
        if (state.editingNoteId !== null) {
          await invoke("update_note", {
            update: {
              id: state.editingNoteId,
              title,
              content: els.noteContent.value,
              solar_date: targetDate,
              is_lunar_recurring: els.noteLunarRecurring.checked,
              color_tag: state.selectedColor,
              is_pinned: els.notePinned.checked,
              reminder_enabled: reminderEnabled,
              reminder_time: reminderTime,
              remind_before_days: remindBeforeDays,
              is_done: state.editingNoteIsDone,
            },
          });
          showToast(
            movedDate
              ? `Đã dời ghi chú sang ngày ${formatDisplayDate(targetDate)}`
              : "Đã cập nhật ghi chú"
          );
        } else {
          await invoke("create_note", {
            draft: {
              title,
              content: els.noteContent.value,
              solar_date: targetDate,
              is_lunar_recurring: els.noteLunarRecurring.checked,
              color_tag: state.selectedColor,
              is_pinned: els.notePinned.checked,
              reminder_enabled: reminderEnabled,
              reminder_time: reminderTime,
              remind_before_days: remindBeforeDays,
            },
          });
          showToast(
            movedDate
              ? `Đã lưu ghi chú cho ngày ${formatDisplayDate(targetDate)}`
              : "Đã lưu ghi chú mới"
          );
        }
        if (movedDate) {
          const [ty, tm] = targetDate.split("-").map(Number);
          state.viewYear = ty;
          state.viewMonth = tm;
          state.selectedDate = targetDate;
        }
        closeNoteForm();
        await reloadAll();
      } catch (err) {
        showToast(`Lỗi lưu ghi chú: ${err}`);
      } finally {
        isSavingNote = false;
        if (saveBtn) {
          saveBtn.disabled = false;
          saveBtn.textContent = "Lưu ghi chú";
        }
      }
    });

    let searchDebounce = null;
    els.globalSearch.addEventListener("input", () => {
      els.archiveQuery.value = els.globalSearch.value;
      if (state.activeView !== "archive" && els.globalSearch.value.trim().length > 0) {
        switchView("archive");
      }
      clearTimeout(searchDebounce);
      searchDebounce = setTimeout(loadArchiveNotes, 180);
    });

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

    els.btnExport.addEventListener("click", async () => {
      closeMoreMenu();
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

    els.btnImport.addEventListener("click", () => {
      closeMoreMenu();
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

    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape") {
        closeMoreMenu();
        closeBgModal();
        closeUpdateModal();
        closeWhatsNewModal();
        if (!els.lowRamModal.classList.contains("hidden")) {
          closeLowRamModal();
        }
        if (!els.noteForm.classList.contains("hidden")) {
          closeNoteForm();
        }
        return;
      }
      if ((e.ctrlKey || e.metaKey) && (e.key.toLowerCase() === "f" || e.key.toLowerCase() === "k")) {
        e.preventDefault();
        if (state.desktop.mode === "desktop") {
          els.btnToWindow.click();
        }
        els.globalSearch.focus();
        els.globalSearch.select();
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
      document.body.classList.add("app-ready");
      showToast("Vui lòng chạy ứng dụng qua môi trường Tauri Desktop.");
      return;
    }

    try {
      if (listen) {
        await listen("desktop-state-changed", (event) => {
          applyDesktopState(event.payload);
        });
        await listen("holidays-synced", async (event) => {
          applyHolidaySyncStatus(event.payload);
          await loadMonthGrid();
          if (state.selectedDate) {
            await loadDayDetails(state.selectedDate);
          }
        });
        await listen("app-update-available", (event) => {
          showUpdateBanner(event.payload);
        });
        await listen("app-update-checked", (event) => {
          const info = event.payload;
          if (info && !info.has_update) {
            showToast(`Bạn đang dùng phiên bản mới nhất (v${info.current_version}).`);
          }
        });
        await listen("day-changed", async (event) => {
          const newToday = String(event.payload || "");
          if (!newToday) return;
          const wasOnOldToday = state.selectedDate === state.today;
          state.today = newToday;
          if (wasOnOldToday) {
            const [y, m] = newToday.split("-").map(Number);
            state.viewYear = y;
            state.viewMonth = m;
            state.selectedDate = newToday;
          }
          await reloadAll();
        });
        await listen("focus-date", async (event) => {
          const targetDate = String(event.payload || "");
          if (!/^\d{4}-\d{2}-\d{2}$/.test(targetDate)) return;
          const [y, m] = targetDate.split("-").map(Number);
          state.viewYear = y;
          state.viewMonth = m;
          state.selectedDate = targetDate;
          switchView("calendar");
          await loadMonthGrid();
          await loadDayDetails(targetDate);
        });
        await listen("notes-updated", async () => {
          await reloadAll();
        });
      }

      const info = await invoke("get_app_info");
      state.today = info.today;
      state.selectedDate = info.today;
      const [y, m] = info.today.split("-").map(Number);
      state.viewYear = y;
      state.viewMonth = m;
      els.statDbPath.textContent = info.db_path;
      els.topbarVersion.textContent = `v${info.app_version}`;
      els.appVersionText.textContent = `Phiên bản hiện tại: v${info.app_version} · Nguồn cập nhật: ${info.github_repo}`;
      els.whatsNewFooterVersion.textContent = `Đang chạy phiên bản v${info.app_version}`;
      applyTheme(info.theme);
      state.weekStart = info.week_start === "sun" ? "sun" : "mon";
      renderWeekdaysHeader();
      applyLowRamMode(info.low_ram_mode);
      applyDesktopState(info.desktop);
      if (info.background) {
        state.background = info.background;
        if (!info.low_ram_mode) {
          renderZodiacBackground();
        }
      }
      applyHolidaySyncStatus(info.holiday_sync);
      if (info.reminder_settings) {
        applyReminderSettings(info.reminder_settings);
      }

      await reloadAll();

      // Tự mở hộp thoại "Có gì mới" đúng 1 lần khi người dùng vừa nâng cấp lên phiên bản mới (chỉ ở chế độ cửa sổ)
      if (info.show_whats_new && info.desktop?.mode !== "desktop") {
        els.topbarVersion.click();
      }
    } finally {
      // Ép trình duyệt chốt layout hoàn toàn rồi mới cho Rust hiện cửa sổ và fade-in êm ái
      void document.body.offsetHeight;
      await new Promise((resolve) => setTimeout(resolve, 35));
      try {
        await invoke("reveal_main_window");
      } catch (_) {}
      requestAnimationFrame(() => {
        requestAnimationFrame(() => {
          document.body.classList.add("app-ready");
        });
      });
    }
  }

  bootstrap();
})();
