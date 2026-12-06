use crate::components::icons::{IconChevronLeft, IconChevronRight};
use crate::types::{AppState, MonthTotals};
use crate::utils::salary::{format_vnd_full, PayslipCalculationResult};
use crate::utils::storage::{format_num_clean, parse_ym, shift_month};
use leptos::prelude::*;

#[component]
pub fn StatsView(
    state: RwSignal<AppState>,
    totals: Memo<MonthTotals>,
    payslip: Memo<PayslipCalculationResult>,
) -> impl IntoView {
    view! {
        <div class="stats-layout">
            <div class="card-glass" style="display:flex;flex-direction:column;gap:14px;">
                <div class="row-between">
                    <h2 style="margin:0;font-size:16px;font-weight:800;">"Thống kê tháng"</h2>
                    <div style="display:flex;align-items:center;gap:6px;">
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
                        <span class="font-mono-num text-xs font-bold" style="padding:8px 12px;border-radius:12px;background:rgba(255,255,255,0.75);">
                            {move || {
                                let (y, m) = parse_ym(&state.get().current_month);
                                format!("{m:02}/{y}")
                            }}
                        </span>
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
                </div>

                <div class="stats-metric-grid">
                    <div class="stats-metric-tile sync-amber">
                        <div style="font-size:11px;font-weight:600;">"Ngày công"</div>
                        <div class="font-mono-num font-extrabold" style="font-size:20px;margin-top:4px;">
                            {move || format_num_clean(totals.get().sum_work)}
                        </div>
                        <Show when={move || totals.get().night_work_days > 0.0}>
                            <div class="font-mono-num" style="font-size:10px;color:#312e81;font-weight:700;margin-top:2px;">
                                {move || {
                                    let t = totals.get();
                                    format!(
                                        "{} ngày · {} đêm",
                                        format_num_clean(t.day_work_days),
                                        format_num_clean(t.night_work_days)
                                    )
                                }}
                            </div>
                        </Show>
                    </div>

                    <div class="stats-metric-tile sync-lime">
                        <div style="font-size:11px;font-weight:600;">"Tăng ca"</div>
                        <div class="font-mono-num font-extrabold" style="font-size:20px;margin-top:4px;">
                            {move || format!("{}h", format_num_clean(totals.get().sum_ot))}
                        </div>
                        <Show when={move || totals.get().night_ot_hours > 0.0}>
                            <div class="font-mono-num" style="font-size:10px;color:#312e81;font-weight:700;margin-top:2px;">
                                {move || {
                                    let t = totals.get();
                                    format!(
                                        "{}h ngày · {}h đêm",
                                        format_num_clean(t.day_ot_hours),
                                        format_num_clean(t.night_ot_hours)
                                    )
                                }}
                            </div>
                        </Show>
                    </div>

                    <div class="stats-metric-tile sync-cyan">
                        <div style="font-size:11px;font-weight:600;">"Chủ nhật"</div>
                        <div class="font-mono-num font-extrabold" style="font-size:20px;margin-top:4px;">
                            {move || format_num_clean(totals.get().sum_sun)}
                        </div>
                    </div>

                    <div class="stats-metric-tile sync-violet">
                        <div style="font-size:11px;font-weight:600;">"Làm lễ"</div>
                        <div class="font-mono-num font-extrabold" style="font-size:20px;margin-top:4px;">
                            {move || format_num_clean(totals.get().sum_holiday)}
                        </div>
                    </div>
                </div>

                <div>
                    <h3 class="text-muted" style="margin:0 0 4px;font-size:12px;font-weight:700;">
                        "Chi tiết nghỉ phép & chuyên cần"
                    </h3>
                    <div class="stats-list">
                        <div class="stats-row">
                            <span class="text-success font-bold">"Tổng công hưởng lương (Công + PN + Lễ)"</span>
                            <span class="font-mono-num text-success font-extrabold">
                                {move || format!("{} ngày", format_num_clean(totals.get().paid_days))}
                            </span>
                        </div>
                        <div class="stats-row">
                            <span class="text-muted">"Phép năm (PN) — hưởng lương, không trừ CC"</span>
                            <span class="font-mono-num font-bold" style="color:#1d4ed8;">
                                {move || {
                                    let total = state.get().settings.annual_leave_total;
                                    let used = totals.get().leave_pn;
                                    let left = total.saturating_sub(used);
                                    format!("{used} ngày (còn {left}/{total})")
                                }}
                            </span>
                        </div>
                        <div class="stats-row">
                            <span class="text-muted">"Nghỉ lễ (PL) — hưởng lương, không trừ CC"</span>
                            <span class="font-mono-num font-bold" style="color:#0369a1;">
                                {move || format!("{} ngày", totals.get().leave_pl)}
                            </span>
                        </div>
                        <div class="stats-row">
                            <span class="text-muted">"Việc riêng (VR) — trừ chuyên cần"</span>
                            <span class="font-mono-num font-bold" style="color:#c2410c;">
                                {move || format!("{} ngày", totals.get().leave_vr)}
                            </span>
                        </div>
                        <div class="stats-row">
                            <span class="text-muted">"Phép bệnh (PB) — trừ chuyên cần"</span>
                            <span class="font-mono-num font-bold" style="color:#7e22ce;">
                                {move || format!("{} ngày", totals.get().leave_pb)}
                            </span>
                        </div>
                        <div class="stats-row">
                            <span class="text-muted">"Nghỉ không phép (KP) — trừ chuyên cần"</span>
                            <span class="font-mono-num font-bold text-danger">
                                {move || format!("{} ngày", totals.get().leave_kp)}
                            </span>
                        </div>
                        <div class="stats-row">
                            <span class="font-bold">"Trạng thái chuyên cần"</span>
                            <span class={move || if totals.get().deduction_leave_days > 0 { "font-extrabold text-danger" } else { "font-extrabold text-success" }}>
                                {move || {
                                    let d = totals.get().deduction_leave_days;
                                    if d > 0 {
                                        format!("Bị trừ chuyên cần ({d} ngày nghỉ)")
                                    } else {
                                        "Đủ chuyên cần".to_string()
                                    }
                                }}
                            </span>
                        </div>
                    </div>
                </div>
            </div>

            <div class="card-glass">
                <h3 style="margin:0 0 8px;font-size:14px;font-weight:800;">
                    {move || {
                        let (y, m) = parse_ym(&state.get().current_month);
                        format!("Tóm tắt thu nhập tháng {m:02}/{y}")
                    }}
                </h3>
                <div class="stats-list">
                    <div class="stats-row">
                        <span class="text-muted">"Tổng lương cơ bản & phụ cấp"</span>
                        <span class="font-mono-num font-bold">
                            {move || format!("{} đ", format_vnd_full(payslip.get().tong_luong))}
                        </span>
                    </div>
                    <div class="stats-row">
                        <span class="text-muted">"Tổng tăng ca"</span>
                        <span class="font-mono-num font-bold">
                            {move || format!("{} đ", format_vnd_full(payslip.get().tong_tang_ca))}
                        </span>
                    </div>
                    <div class="stats-row">
                        <span class="text-muted">"Khoản khác (tiền cơm, thưởng...)"</span>
                        <span class="font-mono-num font-bold">
                            {move || format!("{} đ", format_vnd_full(payslip.get().tong_khoan_khac))}
                        </span>
                    </div>
                    <div class="stats-row">
                        <span class="text-muted">"Tổng thu nhập"</span>
                        <span class="font-mono-num font-bold">
                            {move || format!("{} đ", format_vnd_full(payslip.get().tong_thu_nhap))}
                        </span>
                    </div>
                    <div class="stats-row">
                        <span class="text-muted">"Khấu trừ (BHXH, Công đoàn...)"</span>
                        <span class="font-mono-num font-bold text-danger">
                            {move || format!("-{} đ", format_vnd_full(payslip.get().tong_khau_tru))}
                        </span>
                    </div>
                </div>
                <div class="stats-net-box">
                    <span>"Thực lãnh dự kiến"</span>
                    <span class="font-mono-num">
                        {move || format!("{} đ", format_vnd_full(payslip.get().thuc_lanh))}
                    </span>
                </div>
            </div>
        </div>
    }
}
