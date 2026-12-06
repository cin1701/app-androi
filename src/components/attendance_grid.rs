use crate::components::icons::{
    IconCalendar, IconChevronLeft, IconChevronRight, IconDownload, IconHelp, IconMoon, IconSun,
    IconX,
};
use crate::types::{AppState, GridDayCell, LeaveCode, MonthTotals, WorkShift};
use crate::utils::storage::{
    format_num_clean, format_vi_date, parse_ym, shift_month, today_str, trigger_download,
};
use crate::utils::vn_holidays::{
    days_in_month_gregorian, get_vietnamese_holiday_name, get_vietnamese_holidays_for_year,
    weekday_of,
};
use leptos::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridCol {
    Work,
    Ot,
    Sun,
    Holiday,
}

impl GridCol {
    fn title(&self) -> &'static str {
        match self {
            GridCol::Work => "Ngày công",
            GridCol::Ot => "Tăng ca (giờ)",
            GridCol::Sun => "Chủ nhật",
            GridCol::Holiday => "Làm lễ",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EditingState {
    date_key: String,
    col: GridCol,
}

#[component]
pub fn AttendanceGrid(
    state: RwSignal<AppState>,
    totals: Memo<MonthTotals>,
    on_toast: Callback<String>,
) -> impl IntoView {
    let editing = RwSignal::new(Option::<EditingState>::None);
    let custom_val = RwSignal::new(String::new());
    let modal_shift = RwSignal::new(WorkShift::Day);
    let show_legend = RwSignal::new(false);
    let holiday_modal_year = RwSignal::new(Option::<i32>::None);

    let open_editor = move |date_key: String, col: GridCol| {
        let cell = state
            .get_untracked()
            .grid_data
            .get(&date_key)
            .cloned()
            .unwrap_or_default();
        let cur = match col {
            GridCol::Work => cell.work.as_str(),
            GridCol::Ot => cell.ot.as_str(),
            GridCol::Sun => cell.sun.as_str(),
            GridCol::Holiday => cell.holiday.as_str(),
        };
        let init_custom = if col == GridCol::Work {
            if !cur.is_empty() && LeaveCode::from_str(cur).is_none() && cur != "✓" {
                cur.to_string()
            } else {
                String::new()
            }
        } else if !cur.is_empty() && cur != "✓" {
            cur.to_string()
        } else {
            String::new()
        };
        custom_val.set(init_custom);
        modal_shift.set(cell.shift.unwrap_or(WorkShift::Day));
        editing.set(Some(EditingState { date_key, col }));
    };

    let update_cell = move |date_key: &str, col: GridCol, val: String, shift: WorkShift| {
        let dk = date_key.to_string();
        state.update(|s| {
            let mut next_cell = s.grid_data.get(&dk).cloned().unwrap_or_default();
            match col {
                GridCol::Work => next_cell.work = val,
                GridCol::Ot => next_cell.ot = val,
                GridCol::Sun => next_cell.sun = val,
                GridCol::Holiday => next_cell.holiday = val,
            }
            next_cell.shift = if shift == WorkShift::Night {
                Some(WorkShift::Night)
            } else {
                None
            };
            if next_cell.work.is_empty()
                && next_cell.ot.is_empty()
                && next_cell.sun.is_empty()
                && next_cell.holiday.is_empty()
            {
                s.grid_data.remove(&dk);
            } else {
                s.grid_data.insert(dk, next_cell);
            }
        });
    };

    let handle_select_modal_shift = move |next_shift: WorkShift| {
        modal_shift.set(next_shift);
        if let Some(ed) = editing.get_untracked() {
            state.update(|s| {
                if let Some(cell) = s.grid_data.get_mut(&ed.date_key) {
                    cell.shift = if next_shift == WorkShift::Night {
                        Some(WorkShift::Night)
                    } else {
                        None
                    };
                }
            });
        }
    };

    let apply_value = move |val: String| {
        if let Some(ed) = editing.get_untracked() {
            let is_leave = ed.col == GridCol::Work && LeaveCode::from_str(&val).is_some();
            let shift = if is_leave {
                WorkShift::Day
            } else {
                modal_shift.get_untracked()
            };
            update_cell(&ed.date_key, ed.col, val, shift);
            editing.set(None);
        }
    };

    let handle_custom_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let trimmed = custom_val.get_untracked().trim().to_string();
        if trimmed.is_empty() {
            apply_value(String::new());
            return;
        }
        match trimmed.parse::<f64>() {
            Ok(num) if num.is_finite() && num >= 0.0 => {
                let rounded = (num * 100.0).round() / 100.0;
                apply_value(format_num_clean(rounded));
            }
            _ => {
                on_toast.run("Vui lòng nhập số hợp lệ".to_string());
            }
        }
    };

    let handle_export_csv = move |_| {
        let st = state.get_untracked();
        let (y, m) = parse_ym(&st.current_month);
        let dim = days_in_month_gregorian(y, m);
        const WD_LABELS: [&str; 7] = ["CN", "T2", "T3", "T4", "T5", "T6", "T7"];
        let mut lines = vec!["Ngay,Thu,Ca,NgayCong,TangCa,ChuNhat,LamLe".to_string()];
        for day in 1..=dim {
            let dk = format!("{y:04}-{m:02}-{day:02}");
            let wd = WD_LABELS[weekday_of(y, m, day)];
            let c = st.grid_data.get(&dk).cloned().unwrap_or_default();
            let shift_label = if c.shift == Some(WorkShift::Night) {
                "Ca dem"
            } else {
                "Ca ngay"
            };
            lines.push(format!(
                "{dk},{wd},{shift_label},{},{},{},{}",
                c.work, c.ot, c.sun, c.holiday
            ));
        }
        let csv_content = format!("\u{FEFF}{}", lines.join("\n"));
        let filename = format!("bang-tich-{}.csv", st.current_month);
        if trigger_download(&filename, "text/csv;charset=utf-8;", &csv_content) {
            on_toast.run(format!("Đã tải {filename}"));
        } else {
            on_toast.run("Không thể xuất file trên thiết bị này".to_string());
        }
    };

    view! {
        <div class="grid-container">
            <div class="glass-grid-card">
                <div class="grid-6cols grid-header-row">
                    <div class="grid-header-cell grid-header-month font-mono-num">
                        {move || {
                            let (y, m) = parse_ym(&state.get().current_month);
                            format!("{m:02}.{y}")
                        }}
                    </div>
                    <div class="grid-header-cell" style="color:#fef08a;">"Ngày công"</div>
                    <div class="grid-header-cell" style="color:#d9f99d;">"Tăng ca"</div>
                    <div class="grid-header-cell" style="color:#a5f3fc;">"Chủ nhật"</div>
                    <div class="grid-header-cell" style="color:#ddd6fe;">"Làm lễ"</div>
                </div>

                <div class="grid-6cols grid-summary-row">
                    <div class="grid-summary-label">"Tổng"</div>
                    <div class="grid-summary-cell font-mono-num cell-work-day">
                        {move || format_num_clean(totals.get().sum_work)}
                    </div>
                    <div class="grid-summary-cell font-mono-num cell-ot-day">
                        {move || format_num_clean(totals.get().sum_ot)}
                    </div>
                    <div class="grid-summary-cell font-mono-num cell-sun-day">
                        {move || format_num_clean(totals.get().sum_sun)}
                    </div>
                    <div class="grid-summary-cell font-mono-num cell-hol-day">
                        {move || format_num_clean(totals.get().sum_holiday)}
                    </div>
                </div>

                <div>
                    {move || {
                        let st = state.get();
                        let (y, m) = parse_ym(&st.current_month);
                        let dim = days_in_month_gregorian(y, m);
                        let today = today_str();
                        const WD_LABELS: [&str; 7] = ["CN", "T2", "T3", "T4", "T5", "T6", "T7"];

                        (1..=dim)
                            .map(|day| {
                                let dk = format!("{y:04}-{m:02}-{day:02}");
                                let wd_idx = weekday_of(y, m, day);
                                let wd_text = WD_LABELS[wd_idx];
                                let is_weekend = wd_idx == 0 || wd_idx == 6;
                                let is_today = dk == today;
                                let is_payday = day == 10;
                                let holiday_name = get_vietnamese_holiday_name(y, m, day);
                                let is_holiday = holiday_name.is_some();

                                let cell: GridDayCell = st.grid_data.get(&dk).cloned().unwrap_or_default();
                                let wv = cell.work.clone();
                                let otv = cell.ot.clone();
                                let sunv = cell.sun.clone();
                                let holv = cell.holiday.clone();
                                let is_night = cell.shift == Some(WorkShift::Night);
                                let is_leave = LeaveCode::from_str(&wv).is_some();

                                let work_cls = match wv.as_str() {
                                    "PN" | "PL" => "grid-btn-cell font-mono-num cell-leave-paid",
                                    "VR" | "PB" => "grid-btn-cell font-mono-num cell-leave-deduct",
                                    "KP" => "grid-btn-cell font-mono-num cell-leave-kp",
                                    _ if is_night => "grid-btn-cell font-mono-num cell-work-night",
                                    _ => "grid-btn-cell font-mono-num cell-work-day",
                                };

                                let ot_cls = if is_night {
                                    if otv.is_empty() {
                                        "grid-btn-cell font-mono-num cell-night-empty"
                                    } else {
                                        "grid-btn-cell font-mono-num cell-night-filled"
                                    }
                                } else {
                                    "grid-btn-cell font-mono-num cell-ot-day"
                                };

                                let sun_cls = if is_night {
                                    if sunv.is_empty() {
                                        "grid-btn-cell font-mono-num cell-night-empty"
                                    } else {
                                        "grid-btn-cell font-mono-num cell-night-filled"
                                    }
                                } else {
                                    "grid-btn-cell font-mono-num cell-sun-day"
                                };

                                let hol_cls = if is_night {
                                    if holv.is_empty() {
                                        "grid-btn-cell font-mono-num cell-night-empty"
                                    } else {
                                        "grid-btn-cell font-mono-num cell-night-filled"
                                    }
                                } else {
                                    "grid-btn-cell font-mono-num cell-hol-day"
                                };

                                let mut day_cls = String::from("grid-cell-day font-mono-num");
                                if is_holiday {
                                    day_cls.push_str(" is-holiday");
                                }
                                if is_today {
                                    day_cls.push_str(" is-today");
                                }
                                if is_payday {
                                    day_cls.push_str(" is-payday");
                                }

                                let mut wd_cls = String::from("grid-cell-wd");
                                if is_holiday {
                                    wd_cls.push_str(" is-holiday");
                                } else if is_weekend {
                                    wd_cls.push_str(" is-weekend");
                                }

                                let mut title_parts = Vec::new();
                                if let Some(ref hn) = holiday_name {
                                    title_parts.push(format!("Nghỉ lễ hưởng lương: {hn}"));
                                }
                                if is_payday {
                                    title_parts.push("Ngày 10: Nhận lương".to_string());
                                }
                                let day_title = title_parts.join(" · ");

                                let dk1 = dk.clone();
                                let dk2 = dk.clone();
                                let dk3 = dk.clone();
                                let dk4 = dk.clone();

                                view! {
                                    <div class="grid-6cols grid-day-row">
                                        <div class=day_cls title=day_title>{day}</div>
                                        <div class=wd_cls title=holiday_name.unwrap_or_default()>{wd_text}</div>

                                        <button
                                            type="button"
                                            class=work_cls
                                            aria-label=format!("Ngày công {dk}")
                                            on:click=move |_| open_editor(dk1.clone(), GridCol::Work)
                                        >
                                            <span>{wv.clone()}</span>
                                            {(is_night && !is_leave && !wv.is_empty()).then(|| view! { <IconMoon /> })}
                                        </button>

                                        <button
                                            type="button"
                                            class=ot_cls
                                            aria-label=format!("Tăng ca {dk}")
                                            on:click=move |_| open_editor(dk2.clone(), GridCol::Ot)
                                        >
                                            <span>{otv.clone()}</span>
                                            {(is_night && !otv.is_empty()).then(|| view! { <IconMoon /> })}
                                        </button>

                                        <button
                                            type="button"
                                            class=sun_cls
                                            aria-label=format!("Chủ nhật {dk}")
                                            on:click=move |_| open_editor(dk3.clone(), GridCol::Sun)
                                        >
                                            <span>{sunv.clone()}</span>
                                            {(is_night && !sunv.is_empty()).then(|| view! { <IconMoon /> })}
                                        </button>

                                        <button
                                            type="button"
                                            class=hol_cls
                                            aria-label=format!("Làm lễ {dk}")
                                            on:click=move |_| open_editor(dk4.clone(), GridCol::Holiday)
                                        >
                                            <span>{holv.clone()}</span>
                                            {(is_night && !holv.is_empty()).then(|| view! { <IconMoon /> })}
                                        </button>
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </div>

            <div class="grid-toolbar">
                <div class="month-strip">
                    <button
                        type="button"
                        class="month-nav-icon-btn"
                        aria-label="Tháng trước"
                        on:click=move |_| {
                            state.update(|s| s.current_month = shift_month(&s.current_month, -1));
                        }
                    >
                        <IconChevronLeft />
                    </button>

                    {move || {
                        let cur = state.get().current_month;
                        (-2..=2)
                            .map(|offset| {
                                let ym = shift_month(&cur, offset);
                                let (yy, mm) = parse_ym(&ym);
                                let active = ym == cur;
                                let ym_click = ym.clone();
                                view! {
                                    <button
                                        type="button"
                                        class=if active { "month-chip-btn font-mono-num is-active" } else { "month-chip-btn font-mono-num" }
                                        on:click=move |_| {
                                            let target = ym_click.clone();
                                            state.update(|s| s.current_month = target);
                                        }
                                    >
                                        {format!("{mm}/{yy}")}
                                    </button>
                                }
                            })
                            .collect_view()
                    }}

                    <button
                        type="button"
                        class="month-nav-icon-btn"
                        aria-label="Tháng sau"
                        on:click=move |_| {
                            state.update(|s| s.current_month = shift_month(&s.current_month, 1));
                        }
                    >
                        <IconChevronRight />
                    </button>
                </div>

                <div class="toolbar-actions">
                    <button
                        type="button"
                        class="toolbar-btn toolbar-btn-rose"
                        on:click=move |_| {
                            let (y, _) = parse_ym(&state.get_untracked().current_month);
                            holiday_modal_year.set(Some(y));
                        }
                    >
                        <IconCalendar class="icon-sm" />
                        <span>"Ngày lễ"</span>
                    </button>
                    <button
                        type="button"
                        class="toolbar-btn"
                        on:click=move |_| show_legend.set(true)
                    >
                        <IconHelp />
                        <span>"Chú thích"</span>
                    </button>
                    <button
                        type="button"
                        class="toolbar-btn toolbar-btn-emerald"
                        on:click=handle_export_csv
                    >
                        <IconDownload />
                        <span>"Xuất CSV"</span>
                    </button>
                </div>
            </div>

            <Show when=move || holiday_modal_year.get().is_some()>
                {move || {
                    let yr = holiday_modal_year.get().unwrap_or(2026);
                    let list = get_vietnamese_holidays_for_year(yr);
                    let count = list.len();
                    view! {
                        <div class="modal-overlay" on:click=move |_| holiday_modal_year.set(None)>
                            <div class="modal-sheet" on:click=move |ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between">
                                    <div>
                                        <h3 style="margin:0;font-size:14px;font-weight:800;">
                                            "Ngày lễ Việt Nam hưởng lương"
                                        </h3>
                                        <p class="text-xs text-muted font-mono-num" style="margin:3px 0 0;">
                                            {format!("Tổng cộng {count} ngày trong năm {yr}")}
                                        </p>
                                    </div>
                                    <button
                                        type="button"
                                        class="icon-square-btn"
                                        aria-label="Đóng"
                                        on:click=move |_| holiday_modal_year.set(None)
                                    >
                                        <IconX />
                                    </button>
                                </div>

                                <div class="row-between" style="background:rgba(15,23,42,0.04);border-radius:14px;padding:6px;">
                                    <button
                                        type="button"
                                        class="icon-square-btn"
                                        aria-label="Năm trước"
                                        on:click=move |_| holiday_modal_year.update(|y| *y = y.map(|v| v - 1))
                                    >
                                        <IconChevronLeft />
                                    </button>
                                    <span class="font-mono-num text-xs font-extrabold">
                                        {format!("Năm {yr}")}
                                    </span>
                                    <button
                                        type="button"
                                        class="icon-square-btn"
                                        aria-label="Năm sau"
                                        on:click=move |_| holiday_modal_year.update(|y| *y = y.map(|v| v + 1))
                                    >
                                        <IconChevronRight />
                                    </button>
                                </div>

                                <div style="overflow-y:auto;max-height:48vh;">
                                    {list
                                        .into_iter()
                                        .map(|item| {
                                            let ym_target = format!("{:04}-{:02}", item.year, item.month);
                                            view! {
                                                <button
                                                    type="button"
                                                    class="stats-row"
                                                    style="width:100%;text-align:left;"
                                                    on:click=move |_| {
                                                        let ym = ym_target.clone();
                                                        state.update(|s| s.current_month = ym);
                                                        holiday_modal_year.set(None);
                                                    }
                                                >
                                                    <span class="font-mono-num text-danger font-extrabold" style="flex-shrink:0;">
                                                        {format!("{:02}/{:02} ({})", item.day, item.month, item.weekday)}
                                                    </span>
                                                    <span style="flex:1;color:#0f172a;font-weight:600;">
                                                        {item.name}
                                                    </span>
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                </div>

                                <button
                                    type="button"
                                    class="seg-btn is-active-dark"
                                    style="width:100%;min-height:44px;"
                                    on:click=move |_| holiday_modal_year.set(None)
                                >
                                    "Đóng danh sách"
                                </button>
                            </div>
                        </div>
                    }
                }}
            </Show>

            <Show when=move || show_legend.get()>
                <div class="modal-overlay" on:click=move |_| show_legend.set(false)>
                    <div class="modal-sheet" on:click=move |ev| ev.stop_propagation()>
                        <div class="sheet-grabber"></div>
                        <div class="row-between">
                            <h3 style="margin:0;font-size:14px;font-weight:800;">"Chú thích bảng chấm công"</h3>
                            <button
                                type="button"
                                class="icon-square-btn"
                                aria-label="Đóng"
                                on:click=move |_| show_legend.set(false)
                            >
                                <IconX />
                            </button>
                        </div>

                        <div style="overflow-y:auto;max-height:58vh;">
                            <div class="stats-row">
                                <span class="font-bold" style="color:#1e40af;">"PN · Phép năm"</span>
                                <span class="text-muted">"Hưởng lương, không trừ chuyên cần"</span>
                            </div>
                            <div class="stats-row">
                                <span class="font-bold" style="color:#0369a1;">"PL · Nghỉ lễ"</span>
                                <span class="text-muted">"Hưởng lương, không trừ chuyên cần"</span>
                            </div>
                            <div class="stats-row">
                                <span class="font-bold" style="color:#c2410c;">"VR · Việc riêng"</span>
                                <span class="text-muted">"Bị trừ chuyên cần"</span>
                            </div>
                            <div class="stats-row">
                                <span class="font-bold" style="color:#7e22ce;">"PB · Phép bệnh"</span>
                                <span class="text-muted">"Bị trừ chuyên cần"</span>
                            </div>
                            <div class="stats-row">
                                <span class="font-bold text-danger">"KP · Không phép"</span>
                                <span class="text-muted">"Bị trừ chuyên cần"</span>
                            </div>
                            <div class="stats-row">
                                <span class="font-bold" style="display:inline-flex;align-items:center;gap:4px;">
                                    <IconSun /> "Ca ngày"
                                </span>
                                <span class="text-muted">"Ô vàng sáng · TC 150% / CN 200% / Lễ 300%"</span>
                            </div>
                            <div class="stats-row">
                                <span class="font-bold" style="color:#312e81;display:inline-flex;align-items:center;gap:4px;">
                                    <IconMoon /> "Ca đêm"
                                </span>
                                <span class="text-muted">"Ô xanh tím đậm · Phụ cấp 30% & TC 210%/270%/400%"</span>
                            </div>
                            <div class="stats-row">
                                <span class="font-bold text-danger">"Chữ đỏ · Ngày lễ"</span>
                                <span class="text-muted">"Lễ Việt Nam hưởng lương & nghỉ bù CN"</span>
                            </div>
                            <div class="stats-row">
                                <span class="font-bold font-mono-num" style="color:#ca8a04;">"Ngày 10"</span>
                                <span class="text-muted">"Ngày nhận lương hàng tháng"</span>
                            </div>
                            <div class="stats-row">
                                <span class="font-bold text-success">"Xanh lá"</span>
                                <span class="text-muted">"Ô ngày hôm nay"</span>
                            </div>
                        </div>

                        <button
                            type="button"
                            class="seg-btn is-active-dark"
                            style="width:100%;min-height:44px;"
                            on:click=move |_| show_legend.set(false)
                        >
                            "Đóng chú thích"
                        </button>
                    </div>
                </div>
            </Show>

            <Show when=move || editing.get().is_some()>
                {move || {
                    let ed = editing.get()?;
                    let (ey, em, eday) = {
                        let parts: Vec<&str> = ed.date_key.split('-').collect();
                        let yy = parts.first().and_then(|s| s.parse::<i32>().ok()).unwrap_or(2026);
                        let mm = parts.get(1).and_then(|s| s.parse::<u32>().ok()).unwrap_or(1);
                        let dd = parts.get(2).and_then(|s| s.parse::<u32>().ok()).unwrap_or(1);
                        (yy, mm, dd)
                    };
                    let hol_name = get_vietnamese_holiday_name(ey, em, eday);
                    let annual_total = state.get().settings.annual_leave_total;
                    let used_pn = totals.get().leave_pn;
                    let annual_left = annual_total.saturating_sub(used_pn);

                    Some(view! {
                        <div class="modal-overlay" on:click=move |_| editing.set(None)>
                            <div class="modal-sheet" on:click=move |ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between">
                                    <h3 style="margin:0;font-size:14px;font-weight:800;">
                                        {format!("{} · {}", ed.col.title(), format_vi_date(&ed.date_key))}
                                    </h3>
                                    <button
                                        type="button"
                                        class="icon-square-btn"
                                        aria-label="Đóng"
                                        on:click=move |_| editing.set(None)
                                    >
                                        <IconX />
                                    </button>
                                </div>

                                {hol_name.map(|hn| view! {
                                    <div style="font-size:12px;font-weight:700;color:#e11d48;background:rgba(255,241,242,0.85);border:1px solid rgba(225,29,72,0.2);border-radius:14px;padding:8px 12px;">
                                        {format!("Ngày lễ: {hn} (nghỉ hưởng lương)")}
                                    </div>
                                })}

                                <div style="display:flex;flex-direction:column;gap:6px;">
                                    <div class="choice-grid-2">
                                        <button
                                            type="button"
                                            class=move || if modal_shift.get() == WorkShift::Day { "seg-btn is-active-day" } else { "seg-btn" }
                                            on:click=move |_| handle_select_modal_shift(WorkShift::Day)
                                        >
                                            <IconSun />
                                            <span>"Ca ngày"</span>
                                        </button>
                                        <button
                                            type="button"
                                            class=move || if modal_shift.get() == WorkShift::Night { "seg-btn is-active-night" } else { "seg-btn" }
                                            on:click=move |_| handle_select_modal_shift(WorkShift::Night)
                                        >
                                            <IconMoon />
                                            <span>"Ca đêm"</span>
                                        </button>
                                    </div>
                                    <Show when=move || modal_shift.get() == WorkShift::Night>
                                        <div style="font-size:11px;font-weight:600;color:#1e1b4b;background:rgba(224,231,255,0.72);border-radius:12px;padding:8px 10px;">
                                            "Ca đêm: tự cộng phụ cấp đêm 30% & đồng bộ tăng ca đêm (210% / 270% / 400%)."
                                        </div>
                                    </Show>
                                </div>

                                {if ed.col == GridCol::Work {
                                    view! {
                                        <div style="display:flex;flex-direction:column;gap:10px;">
                                            <div class="choice-grid-3">
                                                <button
                                                    type="button"
                                                    class="seg-btn"
                                                    style="background:rgba(254,243,199,0.75);color:#78350f;"
                                                    on:click=move |_| apply_value("0.5".to_string())
                                                >
                                                    "0.5 công"
                                                </button>
                                                <button
                                                    type="button"
                                                    class="seg-btn"
                                                    style="background:rgba(209,250,229,0.75);color:#065f46;"
                                                    on:click=move |_| apply_value("1".to_string())
                                                >
                                                    "1 công"
                                                </button>
                                                <button
                                                    type="button"
                                                    class="seg-btn"
                                                    style="background:rgba(255,228,230,0.75);color:#9f1239;"
                                                    on:click=move |_| apply_value(String::new())
                                                >
                                                    "Xóa"
                                                </button>
                                            </div>

                                            <div class="row-between" style="font-size:11px;">
                                                <span class="text-muted font-bold">"Nghỉ phép · Hưởng lương & giữ chuyên cần"</span>
                                                <span class="font-mono-num text-blue font-bold">
                                                    {format!("Còn {annual_left}/{annual_total} PN")}
                                                </span>
                                            </div>

                                            <div class="choice-grid-2">
                                                <button
                                                    type="button"
                                                    class="seg-btn"
                                                    style="background:rgba(219,234,254,0.75);color:#1e3a8a;"
                                                    on:click=move |_| apply_value("PN".to_string())
                                                >
                                                    "PN · Phép năm"
                                                </button>
                                                <button
                                                    type="button"
                                                    class="seg-btn"
                                                    style="background:rgba(224,242,254,0.75);color:#075985;"
                                                    on:click=move |_| apply_value("PL".to_string())
                                                >
                                                    "PL · Nghỉ lễ"
                                                </button>
                                            </div>

                                            <div class="text-danger" style="font-size:11px;font-weight:600;">
                                                "Phép khác (bị trừ chuyên cần)"
                                            </div>
                                            <div class="choice-grid-2">
                                                <button
                                                    type="button"
                                                    class="seg-btn"
                                                    style="background:rgba(255,237,213,0.8);color:#9a3412;"
                                                    on:click=move |_| apply_value("VR".to_string())
                                                >
                                                    "VR · Việc riêng"
                                                </button>
                                                <button
                                                    type="button"
                                                    class="seg-btn"
                                                    style="background:rgba(243,232,255,0.8);color:#6b21a8;"
                                                    on:click=move |_| apply_value("PB".to_string())
                                                >
                                                    "PB · Phép bệnh"
                                                </button>
                                                <button
                                                    type="button"
                                                    class="seg-btn"
                                                    style="grid-column:span 2;background:rgba(255,228,230,0.8);color:#9f1239;"
                                                    on:click=move |_| apply_value("KP".to_string())
                                                >
                                                    "KP · Nghỉ không phép"
                                                </button>
                                            </div>

                                            <form on:submit=handle_custom_submit style="display:flex;gap:8px;padding-top:6px;border-top:1px solid rgba(15,23,42,0.08);">
                                                <input
                                                    type="number"
                                                    step="0.05"
                                                    min="0"
                                                    max="2"
                                                    class="glass-input font-mono-num"
                                                    placeholder="Số công tùy chọn (0.75)..."
                                                    prop:value=move || custom_val.get()
                                                    on:input=move |ev| custom_val.set(event_target_value(&ev))
                                                />
                                                <button type="submit" class="primary-glass-cta" style="min-height:42px;">
                                                    "Lưu"
                                                </button>
                                            </form>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div style="display:flex;flex-direction:column;gap:10px;">
                                            <div class="choice-grid-4">
                                                {["0.5", "1", "1.5", "2", "3", "4", "8"]
                                                    .into_iter()
                                                    .map(|v| {
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class="seg-btn font-mono-num"
                                                                on:click=move |_| apply_value(v.to_string())
                                                            >
                                                                {v}
                                                            </button>
                                                        }
                                                    })
                                                    .collect_view()}
                                                <button
                                                    type="button"
                                                    class="seg-btn"
                                                    style="background:rgba(255,228,230,0.8);color:#9f1239;"
                                                    on:click=move |_| apply_value(String::new())
                                                >
                                                    "Xóa"
                                                </button>
                                            </div>

                                            <form on:submit=handle_custom_submit style="display:flex;gap:8px;">
                                                <input
                                                    type="number"
                                                    step="0.1"
                                                    min="0"
                                                    max="24"
                                                    class="glass-input font-mono-num"
                                                    placeholder="Nhập số giờ..."
                                                    prop:value=move || custom_val.get()
                                                    on:input=move |ev| custom_val.set(event_target_value(&ev))
                                                />
                                                <button type="submit" class="primary-glass-cta" style="min-height:44px;">
                                                    "Lưu"
                                                </button>
                                            </form>
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                        </div>
                    })
                }}
            </Show>
        </div>
    }
}
