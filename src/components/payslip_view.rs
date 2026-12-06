use crate::components::icons::{
    IconChevronDown, IconChevronLeft, IconChevronRight, IconPencil, IconPrinter, IconRotateCcw,
    IconSliders, IconX,
};
use crate::types::{AppState, MonthTotals, MonthlyPayslipInput, OtRateKey, PayslipLineKey, RateInputMode};
use crate::utils::salary::{
    format_vnd, format_vnd_f64, format_vnd_full, get_tier_percent, PayslipCalculationResult,
    PayslipLineResult,
};
use crate::utils::storage::{format_num_clean, parse_ym, shift_month, trigger_print};
use leptos::prelude::*;

#[component]
pub fn PayslipView(
    state: RwSignal<AppState>,
    totals: Memo<MonthTotals>,
    payslip: Memo<PayslipCalculationResult>,
    on_open_salary_settings: Callback<()>,
    on_toast: Callback<String>,
) -> impl IntoView {
    let editing_line = RwSignal::new(Option::<PayslipLineResult>::None);
    let override_input = RwSignal::new(String::new());
    let hours_input = RwSignal::new(String::new());
    let show_ot_group = RwSignal::new(true);
    let show_other_group = RwSignal::new(true);

    let open_line_modal = move |line: PayslipLineResult| {
        override_input.set(if line.is_overridden {
            line.final_value.to_string()
        } else {
            String::new()
        });
        hours_input.set(if line.supports_hours && line.extra_hours > 0.0 {
            format_num_clean(line.extra_hours)
        } else {
            String::new()
        });
        editing_line.set(Some(line));
    };

    let set_line_override = move |key: PayslipLineKey, val: Option<f64>| {
        state.update(|s| {
            let month_key = s.current_month.clone();
            let entry = s
                .monthly_payslips
                .entry(month_key)
                .or_insert_with(MonthlyPayslipInput::default);
            match val {
                Some(v) => {
                    entry.overrides.insert(key, v);
                }
                None => {
                    entry.overrides.remove(&key);
                }
            }
        });
    };

    let set_line_hours = move |key: OtRateKey, hrs: Option<f64>| {
        state.update(|s| {
            let month_key = s.current_month.clone();
            let entry = s
                .monthly_payslips
                .entry(month_key)
                .or_insert_with(MonthlyPayslipInput::default);
            match hrs {
                Some(h) if h > 0.0 => {
                    entry.hours.insert(key, h);
                }
                _ => {
                    entry.hours.remove(&key);
                }
            }
        });
    };

    let handle_save_line_modal = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let Some(line) = editing_line.get_untracked() else {
            return;
        };

        if line.supports_hours {
            if let Some(ot_key) = line.key.as_ot_key() {
                let h_trim = hours_input.get_untracked().trim().to_string();
                if h_trim.is_empty() {
                    set_line_hours(ot_key, None);
                } else {
                    match h_trim.parse::<f64>() {
                        Ok(h) if h.is_finite() && h >= 0.0 => set_line_hours(ot_key, Some(h)),
                        _ => {
                            on_toast.run("Số giờ không hợp lệ".to_string());
                            return;
                        }
                    }
                }
            }
        }

        let v_trim = override_input.get_untracked().trim().replace(',', "");
        if v_trim.is_empty() {
            set_line_override(line.key, None);
        } else {
            match v_trim.parse::<f64>() {
                Ok(v) if v.is_finite() && v >= 0.0 => set_line_override(line.key, Some(v.round())),
                _ => {
                    on_toast.run("Số tiền không hợp lệ".to_string());
                    return;
                }
            }
        }

        let label = line.label.clone();
        editing_line.set(None);
        on_toast.run(format!("Đã cập nhật \"{label}\""));
    };

    let handle_reset_line = move |_| {
        let Some(line) = editing_line.get_untracked() else {
            return;
        };
        set_line_override(line.key, None);
        if line.supports_hours {
            if let Some(ot_key) = line.key.as_ot_key() {
                set_line_hours(ot_key, None);
            }
        }
        let label = line.label.clone();
        editing_line.set(None);
        on_toast.run(format!("Đã khôi phục tính tự động cho \"{label}\""));
    };

    let render_rows = move |lines: Vec<PayslipLineResult>| {
        lines
            .into_iter()
            .map(|line| {
                let show_hrs =
                    line.supports_hours && (line.auto_hours > 0.0 || line.extra_hours > 0.0);
                let total_hrs = line.auto_hours + line.extra_hours;
                let line_for_click = line.clone();

                view! {
                    <button
                        type="button"
                        class="ledger-row ledger-row-btn"
                        on:click=move |_| open_line_modal(line_for_click.clone())
                    >
                        <div class="ledger-cell-left">
                            <span style="font-size:13px;font-weight:500;color:#0f172a;" class="truncate">
                                {line.label.clone()}
                            </span>
                            <span style="display:inline-flex;align-items:center;gap:6px;flex-shrink:0;font-size:10px;color:#64748b;">
                                {line.work_days_tag.clone().map(|tag| view! {
                                    <span class="font-mono-num font-bold" style="color:#334155;">{tag}</span>
                                })}
                                {show_hrs.then(|| view! {
                                    <span class="font-mono-num font-bold" style="color:#334155;">
                                        {format!("{}h", format_num_clean(total_hrs))}
                                    </span>
                                })}
                                {line.is_overridden.then(|| view! {
                                    <span class="text-blue font-bold">"Sửa tay"</span>
                                })}
                                <span class="no-print" style="opacity:0.55;display:inline-flex;"><IconPencil /></span>
                            </span>
                        </div>
                        <div class="ledger-cell-right font-mono-num">
                            {format_vnd(line.final_value)}
                        </div>
                    </button>
                }
            })
            .collect_view()
    };

    view! {
        <div class="payslip-container">
            <div class="card-glass no-print">
                <div class="payslip-topbar">
                    <div class="month-switcher">
                        <button
                            type="button"
                            class="icon-square-btn"
                            aria-label="Tháng trước"
                            on:click=move |_| {
                                state.update(|s| s.current_month = shift_month(&s.current_month, -1));
                            }
                        >
                            <IconChevronLeft />
                        </button>

                        <div>
                            <div class="font-mono-num" style="font-size:14px;font-weight:800;">
                                {move || {
                                    let (y, m) = parse_ym(&state.get().current_month);
                                    format!("Phiếu lương {m:02}/{y}")
                                }}
                            </div>
                            <div class="font-mono-num text-muted" style="font-size:11px;margin-top:2px;">
                                {move || {
                                    let st = state.get();
                                    let t = totals.get();
                                    let p = payslip.get();
                                    let mode = if st.salary_config.prorate_by_work_days {
                                        format!(
                                            "Theo công: {}/{}",
                                            format_num_clean(t.paid_days),
                                            format_num_clean(st.salary_config.standard_work_days)
                                        )
                                    } else {
                                        "Cố định đủ tháng".to_string()
                                    };
                                    format!(
                                        "{mode} · Lương CB: {} · 1h: {}",
                                        format_vnd_f64(st.salary_config.luong_cb),
                                        format_vnd_f64(p.hourly_base)
                                    )
                                }}
                            </div>
                        </div>

                        <button
                            type="button"
                            class="icon-square-btn"
                            aria-label="Tháng sau"
                            on:click=move |_| {
                                state.update(|s| s.current_month = shift_month(&s.current_month, 1));
                            }
                        >
                            <IconChevronRight />
                        </button>
                    </div>

                    <div class="payslip-btn-row">
                        <button
                            type="button"
                            class="soft-glass-btn"
                            on:click=move |_| on_open_salary_settings.run(())
                        >
                            <IconSliders />
                            <span>"Mức lương"</span>
                        </button>

                        <Show when=move || {
                            let st = state.get();
                            st.monthly_payslips
                                .get(&st.current_month)
                                .map(|m| !m.overrides.is_empty() || !m.hours.is_empty())
                                .unwrap_or(false)
                        }>
                            <button
                                type="button"
                                class="soft-glass-btn"
                                on:click=move |_| {
                                    state.update(|s| {
                                        let m = s.current_month.clone();
                                        s.monthly_payslips.remove(&m);
                                    });
                                    on_toast.run("Đã đồng bộ lại toàn bộ theo bảng công & cài đặt".to_string());
                                }
                            >
                                <IconRotateCcw />
                                <span>"Đồng bộ lại"</span>
                            </button>
                        </Show>

                        <button
                            type="button"
                            class="primary-glass-cta"
                            style="display:inline-flex;align-items:center;gap:6px;"
                            on:click=move |_| trigger_print()
                        >
                            <IconPrinter />
                            <span>"In phiếu"</span>
                        </button>
                    </div>
                </div>

                <div class="sync-strip">
                    <div class="sync-tile sync-amber">
                        <span class="truncate">
                            {move || {
                                let t = totals.get();
                                if t.night_work_days > 0.0 {
                                    format!("Công ({} đêm)", format_num_clean(t.night_work_days))
                                } else {
                                    "Công".to_string()
                                }
                            }}
                        </span>
                        <span class="font-mono-num font-extrabold">
                            {move || format_num_clean(totals.get().paid_days)}
                        </span>
                    </div>

                    <div class="sync-tile sync-lime">
                        <span class="truncate">
                            {move || {
                                let st = state.get();
                                let t = totals.get();
                                let d = get_tier_percent(st.salary_config.ot_target_key);
                                if t.night_ot_hours > 0.0 {
                                    let n = get_tier_percent(st.salary_config.night_ot_target_key);
                                    format!("TC ({d}%/{n}%)")
                                } else {
                                    format!("TC ({d}%)")
                                }
                            }}
                        </span>
                        <span class="font-mono-num font-extrabold">
                            {move || format!("{}h", format_num_clean(totals.get().sum_ot))}
                        </span>
                    </div>

                    <div class="sync-tile sync-cyan">
                        <span class="truncate">
                            {move || {
                                let st = state.get();
                                let t = totals.get();
                                let d = get_tier_percent(st.salary_config.sunday_target_key);
                                if t.night_sun_val > 0.0 {
                                    let n = get_tier_percent(st.salary_config.night_sunday_target_key);
                                    format!("CN ({d}%/{n}%)")
                                } else {
                                    format!("CN ({d}%)")
                                }
                            }}
                        </span>
                        <span class="font-mono-num font-extrabold">
                            {move || {
                                let st = state.get();
                                let t = totals.get();
                                let unit = if st.salary_config.sunday_mode == RateInputMode::Days { "d" } else { "h" };
                                format!("{}{unit}", format_num_clean(t.sum_sun))
                            }}
                        </span>
                    </div>

                    <div class="sync-tile sync-violet">
                        <span class="truncate">
                            {move || {
                                let st = state.get();
                                let t = totals.get();
                                let d = get_tier_percent(st.salary_config.holiday_target_key);
                                if t.night_holiday_val > 0.0 {
                                    let n = get_tier_percent(st.salary_config.night_holiday_target_key);
                                    format!("Lễ ({d}%/{n}%)")
                                } else {
                                    format!("Lễ ({d}%)")
                                }
                            }}
                        </span>
                        <span class="font-mono-num font-extrabold">
                            {move || {
                                let st = state.get();
                                let t = totals.get();
                                let unit = if st.salary_config.holiday_mode == RateInputMode::Days { "d" } else { "h" };
                                format!("{}{unit}", format_num_clean(t.sum_holiday))
                            }}
                        </span>
                    </div>
                </div>
            </div>

            <div class="ledger-sheet">
                <div class="ledger-row" style="background:rgba(254,243,199,0.72);border-bottom:1.5px solid rgba(15,23,42,0.45);font-size:13px;">
                    <div class="ledger-cell-left">
                        <span class="font-bold">"Số ngày công"</span>
                        <span class="font-mono-num text-muted" style="font-size:11px;">
                            {move || {
                                let t = totals.get();
                                let mut parts = vec![format!("Ngày: {}", format_num_clean(t.day_work_days))];
                                if t.night_work_days > 0.0 {
                                    parts.push(format!("Đêm: {}", format_num_clean(t.night_work_days)));
                                }
                                let paid_leaves = t.leave_pn + t.leave_pl;
                                if paid_leaves > 0 {
                                    parts.push(format!("PN/Lễ: {paid_leaves}"));
                                }
                                parts.join(" · ")
                            }}
                        </span>
                    </div>
                    <div class="ledger-cell-right font-mono-num font-extrabold">
                        {move || {
                            let st = state.get();
                            let t = totals.get();
                            format!(
                                "{} / {} công",
                                format_num_clean(t.paid_days),
                                format_num_clean(st.salary_config.standard_work_days)
                            )
                        }}
                    </div>
                </div>

                <div class="ledger-section-head">
                    <div class="ledger-cell-left" style="justify-content:center;">"MỨC LƯƠNG"</div>
                    <div class="ledger-cell-right" style="justify-content:center;">"THÀNH TIỀN"</div>
                </div>
                <div>{move || render_rows(payslip.get().salary_lines)}</div>

                <div class="ledger-total-row">
                    <div class="ledger-cell-left" style="justify-content:center;">"TỔNG LƯƠNG"</div>
                    <div class="ledger-cell-right font-mono-num">
                        {move || format_vnd_full(payslip.get().tong_luong)}
                    </div>
                </div>

                <button
                    type="button"
                    class="ledger-section-head is-lime"
                    on:click=move |_| show_ot_group.update(|v| *v = !*v)
                >
                    <div class="ledger-cell-left" style="justify-content:center;gap:6px;">
                        <span>"TĂNG CA"</span>
                        <span class=move || if show_ot_group.get() { "no-print chevron-rot is-open" } else { "no-print chevron-rot" }>
                            <IconChevronDown />
                        </span>
                    </div>
                    <div class="ledger-cell-right" style="justify-content:center;">"THÀNH TIỀN"</div>
                </button>
                <div class="print-show" style=move || if show_ot_group.get() { "display:block;" } else { "display:none;" }>
                    {move || render_rows(payslip.get().ot_lines)}
                </div>

                <div class="ledger-total-row is-lime">
                    <div class="ledger-cell-left" style="justify-content:center;">"TỔNG TĂNG CA"</div>
                    <div class="ledger-cell-right font-mono-num">
                        {move || format_vnd_full(payslip.get().tong_tang_ca)}
                    </div>
                </div>

                <button
                    type="button"
                    class="ledger-section-head"
                    on:click=move |_| show_other_group.update(|v| *v = !*v)
                >
                    <div class="ledger-cell-left" style="justify-content:center;gap:6px;">
                        <span>"KHOẢN KHÁC"</span>
                        <span class=move || if show_other_group.get() { "no-print chevron-rot is-open" } else { "no-print chevron-rot" }>
                            <IconChevronDown />
                        </span>
                    </div>
                    <div class="ledger-cell-right" style="justify-content:center;">"THÀNH TIỀN"</div>
                </button>
                <div class="print-show" style=move || if show_other_group.get() { "display:block;" } else { "display:none;" }>
                    {move || render_rows(payslip.get().other_lines)}
                </div>

                <div class="ledger-total-row">
                    <div class="ledger-cell-left" style="justify-content:center;">"TỔNG KHOẢN KHÁC"</div>
                    <div class="ledger-cell-right font-mono-num">
                        {move || format_vnd_full(payslip.get().tong_khoan_khac)}
                    </div>
                </div>

                <div class="ledger-total-row">
                    <div class="ledger-cell-left">"TỔNG THU NHẬP"</div>
                    <div class="ledger-cell-right font-mono-num">
                        {move || format_vnd_full(payslip.get().tong_thu_nhap)}
                    </div>
                </div>

                <div>{move || render_rows(payslip.get().deduction_lines)}</div>

                <div class="ledger-net-row">
                    <div class="ledger-cell-left">"THỰC LÃNH"</div>
                    <div class="ledger-cell-right font-mono-num">
                        {move || format_vnd_full(payslip.get().thuc_lanh)}
                    </div>
                </div>
            </div>

            <p class="no-print text-muted" style="font-size:11px;margin:0 4px;">
                {move || {
                    let (y, m) = parse_ym(&state.get().current_month);
                    format!("Chạm vào từng dòng trên phiếu để nhập thêm giờ hoặc chỉnh số tiền riêng tháng {m:02}/{y}.")
                }}
            </p>

            <Show when=move || editing_line.get().is_some()>
                {move || {
                    let line = editing_line.get()?;
                    let (y, m) = parse_ym(&state.get().current_month);
                    let show_reset = line.is_overridden || line.extra_hours > 0.0;
                    Some(view! {
                        <div class="modal-overlay" on:click=move |_| editing_line.set(None)>
                            <div class="modal-sheet" on:click=move |ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between" style="align-items:flex-start;">
                                    <div>
                                        <h3 style="margin:0;font-size:14px;font-weight:800;">{line.label.clone()}</h3>
                                        <p class="text-xs text-muted" style="margin:3px 0 0;">{line.hint.clone()}</p>
                                    </div>
                                    <button
                                        type="button"
                                        class="icon-square-btn"
                                        aria-label="Đóng"
                                        on:click=move |_| editing_line.set(None)
                                    >
                                        <IconX />
                                    </button>
                                </div>

                                <div class="row-between" style="background:rgba(15,23,42,0.04);border-radius:14px;padding:10px 12px;font-size:12px;">
                                    <span class="text-muted">"Tính tự động hiện tại"</span>
                                    <span class="font-mono-num font-bold">
                                        {format!("{} đ", format_vnd_full(line.auto_value))}
                                    </span>
                                </div>

                                <form on:submit=handle_save_line_modal style="display:flex;flex-direction:column;gap:12px;">
                                    {line.supports_hours.then(|| {
                                        let label_txt = if line.auto_hours > 0.0 {
                                            format!("Giờ nhập thêm (đã có {}h từ bảng công)", format_num_clean(line.auto_hours))
                                        } else {
                                            format!("Số giờ (mức {}%)", line.percent.unwrap_or(150))
                                        };
                                        view! {
                                            <div>
                                                <label style="display:block;font-size:12px;font-weight:600;margin-bottom:4px;">
                                                    {label_txt}
                                                </label>
                                                <input
                                                    type="number"
                                                    step="0.5"
                                                    min="0"
                                                    class="glass-input font-mono-num"
                                                    placeholder="0"
                                                    prop:value=move || hours_input.get()
                                                    on:input=move |ev| hours_input.set(event_target_value(&ev))
                                                />
                                            </div>
                                        }
                                    })}

                                    <div>
                                        <label style="display:block;font-size:12px;font-weight:600;margin-bottom:4px;">
                                            {format!("Ghi đè số tiền tháng {m:02}/{y} (VNĐ) — để trống nếu tính tự động")}
                                        </label>
                                        <input
                                            type="number"
                                            step="1000"
                                            min="0"
                                            class="glass-input font-mono-num"
                                            placeholder=format!("Tự động: {}", format_vnd_full(line.auto_value))
                                            prop:value=move || override_input.get()
                                            on:input=move |ev| override_input.set(event_target_value(&ev))
                                        />
                                    </div>

                                    <div style="display:flex;gap:8px;">
                                        {show_reset.then(|| view! {
                                            <button
                                                type="button"
                                                class="soft-glass-btn"
                                                style="min-height:44px;"
                                                on:click=handle_reset_line
                                            >
                                                "Dùng tự động"
                                            </button>
                                        })}
                                        <button
                                            type="submit"
                                            class="primary-glass-cta"
                                            style="flex:1;min-height:44px;"
                                        >
                                            "Lưu thay đổi"
                                        </button>
                                    </div>
                                </form>
                            </div>
                        </div>
                    })
                }}
            </Show>
        </div>
    }
}
