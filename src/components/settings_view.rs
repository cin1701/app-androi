use crate::components::icons::{
    IconBell, IconChevronDown, IconCopy, IconDatabase, IconDollar, IconDownload, IconMail,
    IconUpload,
};
use crate::types::{AppState, MonthTotals, OtRateKey, RateInputMode, ReminderDays, TabId};
use crate::utils::salary::{
    format_vnd_f64, format_vnd_full, get_tier_percent, PayslipCalculationResult, OT_RATE_TIERS,
};
use crate::utils::storage::{
    build_backup_json, copy_to_clipboard, encode_uri_component, format_num_clean,
    notification_permission_status, now_stamp, parse_backup_json, parse_ym,
    request_notification_permission, today_str, trigger_download, ImportedBackup,
};
use leptos::prelude::*;
use wasm_bindgen::{closure::Closure, JsCast};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSectionId {
    Salary,
    Backup,
    Reminder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SalarySubId {
    Mode,
    Ot,
    Income,
    Deduction,
    Preview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BackupSubId {
    Json,
    Gmail,
    Leave,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReminderSubId {
    Schedule,
    Test,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OtPickerId {
    OtTargetKey,
    SundayTargetKey,
    HolidayTargetKey,
    NightOtTargetKey,
    NightSundayTargetKey,
    NightHolidayTargetKey,
}

#[derive(Debug, Clone, Copy)]
enum IntConfigField {
    LuongCb,
    HieuSuat,
    ChuyenCan,
    HoTroDiLai,
    HoTroNhaO,
    PhuCapKyNang,
    PhuCapCv,
    PhuCapTrachNhiem,
    TroCapSinhHoat,
    LienLac,
    ThamNien,
    MealAllowancePerDay,
    InsuranceBase,
    CongDoan,
    ThueTncnDefault,
    KhauTruDefault,
}

#[component]
pub fn SettingsView(
    state: RwSignal<AppState>,
    totals: Memo<MonthTotals>,
    payslip: Memo<PayslipCalculationResult>,
    open_section: RwSignal<Option<SettingsSectionId>>,
    on_toast: Callback<String>,
    on_test_reminder: Callback<()>,
) -> impl IntoView {
    let open_salary_sub = RwSignal::new(Option::<SalarySubId>::None);
    let open_ot_picker = RwSignal::new(Option::<OtPickerId>::None);
    let open_backup_sub = RwSignal::new(Option::<BackupSubId>::None);
    let open_reminder_sub = RwSignal::new(Option::<ReminderSubId>::None);
    let confirm_import = RwSignal::new(Option::<ImportedBackup>::None);

    let toggle_section = move |id: SettingsSectionId| {
        open_section.update(|cur| *cur = if *cur == Some(id) { None } else { Some(id) });
    };
    let toggle_salary_sub = move |id: SalarySubId| {
        open_salary_sub.update(|cur| *cur = if *cur == Some(id) { None } else { Some(id) });
    };
    let toggle_backup_sub = move |id: BackupSubId| {
        open_backup_sub.update(|cur| *cur = if *cur == Some(id) { None } else { Some(id) });
    };
    let toggle_reminder_sub = move |id: ReminderSubId| {
        open_reminder_sub.update(|cur| *cur = if *cur == Some(id) { None } else { Some(id) });
    };

    let get_int_field = move |field: IntConfigField| -> f64 {
        let cfg = &state.get().salary_config;
        match field {
            IntConfigField::LuongCb => cfg.luong_cb,
            IntConfigField::HieuSuat => cfg.hieu_suat,
            IntConfigField::ChuyenCan => cfg.chuyen_can,
            IntConfigField::HoTroDiLai => cfg.ho_tro_di_lai,
            IntConfigField::HoTroNhaO => cfg.ho_tro_nha_o,
            IntConfigField::PhuCapKyNang => cfg.phu_cap_ky_nang,
            IntConfigField::PhuCapCv => cfg.phu_cap_cv,
            IntConfigField::PhuCapTrachNhiem => cfg.phu_cap_trach_nhiem,
            IntConfigField::TroCapSinhHoat => cfg.tro_cap_sinh_hoat,
            IntConfigField::LienLac => cfg.lien_lac,
            IntConfigField::ThamNien => cfg.tham_nien,
            IntConfigField::MealAllowancePerDay => cfg.meal_allowance_per_day,
            IntConfigField::InsuranceBase => cfg.insurance_base,
            IntConfigField::CongDoan => cfg.cong_doan,
            IntConfigField::ThueTncnDefault => cfg.thue_tncn_default,
            IntConfigField::KhauTruDefault => cfg.khau_tru_default,
        }
    };

    let set_int_field = move |field: IntConfigField, raw: String| {
        let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
        let val = if digits.is_empty() {
            0.0
        } else {
            digits.parse::<f64>().unwrap_or(0.0)
        };
        state.update(|s| {
            let cfg = &mut s.salary_config;
            match field {
                IntConfigField::LuongCb => cfg.luong_cb = val,
                IntConfigField::HieuSuat => cfg.hieu_suat = val,
                IntConfigField::ChuyenCan => cfg.chuyen_can = val,
                IntConfigField::HoTroDiLai => cfg.ho_tro_di_lai = val,
                IntConfigField::HoTroNhaO => cfg.ho_tro_nha_o = val,
                IntConfigField::PhuCapKyNang => cfg.phu_cap_ky_nang = val,
                IntConfigField::PhuCapCv => cfg.phu_cap_cv = val,
                IntConfigField::PhuCapTrachNhiem => cfg.phu_cap_trach_nhiem = val,
                IntConfigField::TroCapSinhHoat => cfg.tro_cap_sinh_hoat = val,
                IntConfigField::LienLac => cfg.lien_lac = val,
                IntConfigField::ThamNien => cfg.tham_nien = val,
                IntConfigField::MealAllowancePerDay => cfg.meal_allowance_per_day = val,
                IntConfigField::InsuranceBase => cfg.insurance_base = val,
                IntConfigField::CongDoan => cfg.cong_doan = val,
                IntConfigField::ThueTncnDefault => cfg.thue_tncn_default = val,
                IntConfigField::KhauTruDefault => cfg.khau_tru_default = val,
            }
        });
    };

    let get_ot_picker_val = move |id: OtPickerId| -> OtRateKey {
        let cfg = &state.get().salary_config;
        match id {
            OtPickerId::OtTargetKey => cfg.ot_target_key,
            OtPickerId::SundayTargetKey => cfg.sunday_target_key,
            OtPickerId::HolidayTargetKey => cfg.holiday_target_key,
            OtPickerId::NightOtTargetKey => cfg.night_ot_target_key,
            OtPickerId::NightSundayTargetKey => cfg.night_sunday_target_key,
            OtPickerId::NightHolidayTargetKey => cfg.night_holiday_target_key,
        }
    };

    let set_ot_picker_val = move |id: OtPickerId, key: OtRateKey| {
        state.update(|s| {
            let cfg = &mut s.salary_config;
            match id {
                OtPickerId::OtTargetKey => cfg.ot_target_key = key,
                OtPickerId::SundayTargetKey => cfg.sunday_target_key = key,
                OtPickerId::HolidayTargetKey => cfg.holiday_target_key = key,
                OtPickerId::NightOtTargetKey => cfg.night_ot_target_key = key,
                OtPickerId::NightSundayTargetKey => cfg.night_sunday_target_key = key,
                OtPickerId::NightHolidayTargetKey => cfg.night_holiday_target_key = key,
            }
        });
    };

    fn build_gmail_body_text(st: &AppState, t: &MonthTotals) -> String {
        [
            format!("Sao lưu bảng chấm công tháng {}", st.current_month),
            format!(
                "- Ngày công: {} (Ngày: {}, Đêm: {})",
                format_num_clean(t.sum_work),
                format_num_clean(t.day_work_days),
                format_num_clean(t.night_work_days)
            ),
            format!(
                "- Tăng ca: {} (Ngày: {}, Đêm: {})",
                format_num_clean(t.sum_ot),
                format_num_clean(t.day_ot_hours),
                format_num_clean(t.night_ot_hours)
            ),
            format!("- Chủ nhật: {}", format_num_clean(t.sum_sun)),
            format!("- Làm lễ: {}", format_num_clean(t.sum_holiday)),
            format!(
                "- Phép năm: {} | Phép lễ: {} | Việc riêng: {} | Bệnh: {} | Không phép: {}",
                t.leave_pn, t.leave_pl, t.leave_vr, t.leave_pb, t.leave_kp
            ),
            String::new(),
            "--- DỮ LIỆU KHÔI PHỤC (JSON) ---".to_string(),
            build_backup_json(st),
        ]
        .join("\n")
    }

    let handle_export_json = move |_| {
        let st = state.get_untracked();
        let payload = build_backup_json(&st);
        let fname = format!("cham-cong-backup-{}.json", today_str());
        if trigger_download(&fname, "application/json;charset=utf-8;", &payload) {
            on_toast.run("Đã xuất file dữ liệu JSON".to_string());
        } else {
            on_toast.run("Không thể tải file trực tiếp, hãy dùng nút Sao chép".to_string());
        }
    };

    let handle_import_file = move |ev: leptos::ev::Event| {
        let Some(input) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
        else {
            return;
        };
        let Some(files) = input.files() else {
            return;
        };
        let Some(file) = files.get(0) else {
            return;
        };
        let Ok(reader) = web_sys::FileReader::new() else {
            return;
        };
        let reader_clone = reader.clone();
        let cb = Closure::wrap(Box::new(move |_e: wasm_bindgen::JsValue| {
            if let Ok(res) = reader_clone.result() {
                if let Some(text) = res.as_string() {
                    if let Some(parsed) = parse_backup_json(&text) {
                        confirm_import.set(Some(parsed));
                    } else {
                        on_toast.run("File không đúng định dạng sao lưu".to_string());
                    }
                } else {
                    on_toast.run("Không thể đọc file JSON".to_string());
                }
            }
        }) as Box<dyn FnMut(_)>);
        reader.set_onload(Some(cb.as_ref().unchecked_ref()));
        cb.forget();
        let _ = reader.read_as_text(&file);
        input.set_value("");
    };

    let render_ot_picker = move |id: OtPickerId, title: &'static str, is_night: bool| {
        let box_style = if is_night {
            "border-color:rgba(99,102,241,0.28);background:rgba(224,231,255,0.45);"
        } else {
            ""
        };
        view! {
            <div class="sub-card" style=box_style>
                <button
                    type="button"
                    class="sub-trigger"
                    aria-expanded=move || if open_ot_picker.get() == Some(id) { "true" } else { "false" }
                    on:click=move |_| {
                        open_ot_picker.update(|cur| *cur = if *cur == Some(id) { None } else { Some(id) });
                    }
                >
                    <span class="font-bold" style=if is_night { "color:#1e1b4b;" } else { "" }>{title}</span>
                    <span style="display:inline-flex;align-items:center;gap:8px;flex-shrink:0;">
                        <span
                            class="font-mono-num font-extrabold"
                            style=if is_night {
                                "color:#312e81;font-size:12px;"
                            } else {
                                "color:#0f172a;font-size:12px;"
                            }
                        >
                            {move || format!("{}%", get_tier_percent(get_ot_picker_val(id)))}
                        </span>
                        <span class=move || if open_ot_picker.get() == Some(id) { "chevron-rot is-open" } else { "chevron-rot" }>
                            <IconChevronDown />
                        </span>
                    </span>
                </button>

                <Show when=move || open_ot_picker.get() == Some(id)>
                    <div class="sub-body">
                        <div class="choice-grid-4">
                            {OT_RATE_TIERS
                                .into_iter()
                                .map(|tier| {
                                    view! {
                                        <button
                                            type="button"
                                            class=move || {
                                                let selected = get_ot_picker_val(id) == tier.key;
                                                if selected {
                                                    if is_night {
                                                        "seg-btn font-mono-num is-active-night"
                                                    } else {
                                                        "seg-btn font-mono-num is-active-dark"
                                                    }
                                                } else {
                                                    "seg-btn font-mono-num"
                                                }
                                            }
                                            on:click=move |_| {
                                                set_ot_picker_val(id, tier.key);
                                                open_ot_picker.set(None);
                                            }
                                        >
                                            {format!("{}%", tier.percent)}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                </Show>
            </div>
        }
    };

    let income_fields: [(IntConfigField, &'static str); 12] = [
        (IntConfigField::LuongCb, "Lương CB / tháng"),
        (IntConfigField::HieuSuat, "Hiệu suất / tháng"),
        (IntConfigField::ChuyenCan, "Chuyên cần / tháng"),
        (IntConfigField::HoTroDiLai, "Hỗ trợ đi lại / tháng"),
        (IntConfigField::HoTroNhaO, "Hỗ trợ Nhà ở / tháng"),
        (IntConfigField::PhuCapKyNang, "Phụ cấp kỹ năng / tháng"),
        (IntConfigField::PhuCapCv, "Phụ cấp CV / tháng"),
        (IntConfigField::PhuCapTrachNhiem, "Phụ cấp Trách nhiệm / tháng"),
        (IntConfigField::TroCapSinhHoat, "Trợ cấp sinh hoạt / tháng"),
        (IntConfigField::LienLac, "Liên Lạc / tháng"),
        (IntConfigField::ThamNien, "Thâm niên / tháng"),
        (IntConfigField::MealAllowancePerDay, "Tiền cơm / ngày đi làm"),
    ];

    let deduction_fields: [(IntConfigField, &'static str); 3] = [
        (IntConfigField::CongDoan, "Công Đoàn / tháng"),
        (IntConfigField::ThueTncnDefault, "Thuế TNCN / tháng"),
        (IntConfigField::KhauTruDefault, "Khấu trừ khác / tháng"),
    ];

    view! {
        <div class="settings-container">
            <section class="accordion-card">
                <button
                    type="button"
                    class="accordion-trigger"
                    aria-expanded=move || if open_section.get() == Some(SettingsSectionId::Salary) { "true" } else { "false" }
                    on:click=move |_| toggle_section(SettingsSectionId::Salary)
                >
                    <div style="display:flex;align-items:center;gap:12px;min-width:0;">
                        <div class="section-icon-box" style="background:rgba(254,243,199,0.9);color:#92400e;">
                            <IconDollar />
                        </div>
                        <div style="min-width:0;">
                            <h2 style="margin:0;font-size:15px;font-weight:800;">
                                "Mức lương & Cách tính tự động"
                            </h2>
                            <p class="font-mono-num text-muted truncate" style="margin:3px 0 0;font-size:12px;">
                                {move || {
                                    let st = state.get();
                                    let (y, m) = parse_ym(&st.current_month);
                                    let p = payslip.get();
                                    format!(
                                        "Lương CB: {} đ · Thực lãnh {m:02}/{y}: {} đ",
                                        format_vnd_f64(st.salary_config.luong_cb),
                                        format_vnd_full(p.thuc_lanh)
                                    )
                                }}
                            </p>
                        </div>
                    </div>
                    <span class=move || if open_section.get() == Some(SettingsSectionId::Salary) { "chevron-rot is-open" } else { "chevron-rot" }>
                        <IconChevronDown class="icon-md" />
                    </span>
                </button>

                <Show when=move || open_section.get() == Some(SettingsSectionId::Salary)>
                    <div class="accordion-body">
                        <div class="sub-card">
                            <button
                                type="button"
                                class="sub-trigger"
                                aria-expanded=move || if open_salary_sub.get() == Some(SalarySubId::Mode) { "true" } else { "false" }
                                on:click=move |_| toggle_salary_sub(SalarySubId::Mode)
                            >
                                <span class="font-bold">"1. Cách tính công & giờ chuẩn"</span>
                                <span style="display:inline-flex;align-items:center;gap:8px;flex-shrink:0;">
                                    <span class="font-mono-num text-muted" style="font-size:11px;font-weight:600;">
                                        {move || {
                                            let cfg = &state.get().salary_config;
                                            let mode = if cfg.prorate_by_work_days {
                                                format!("{} công", format_num_clean(cfg.standard_work_days))
                                            } else {
                                                "Cố định".to_string()
                                            };
                                            format!("{mode} · {}h/ngày", format_num_clean(cfg.hours_per_day))
                                        }}
                                    </span>
                                    <span class=move || if open_salary_sub.get() == Some(SalarySubId::Mode) { "chevron-rot is-open" } else { "chevron-rot" }>
                                        <IconChevronDown />
                                    </span>
                                </span>
                            </button>

                            <Show when=move || open_salary_sub.get() == Some(SalarySubId::Mode)>
                                <div class="sub-body">
                                    <div class="choice-grid-2">
                                        <button
                                            type="button"
                                            class=move || if state.get().salary_config.prorate_by_work_days { "seg-btn is-active-dark" } else { "seg-btn" }
                                            on:click=move |_| state.update(|s| s.salary_config.prorate_by_work_days = true)
                                        >
                                            "Chia theo ngày công"
                                        </button>
                                        <button
                                            type="button"
                                            class=move || if !state.get().salary_config.prorate_by_work_days { "seg-btn is-active-dark" } else { "seg-btn" }
                                            on:click=move |_| state.update(|s| s.salary_config.prorate_by_work_days = false)
                                        >
                                            "Cố định đủ tháng"
                                        </button>
                                    </div>

                                    <div style="background:rgba(254,243,199,0.72);border-radius:14px;padding:10px 12px;color:#78350f;display:flex;flex-direction:column;gap:8px;">
                                        <div class="font-bold">
                                            {move || format!("Cột Ngày công: Tính theo Lương CB ({} đ/ngày)", format_vnd_f64(payslip.get().daily_base))}
                                        </div>
                                        <Show when=move || state.get().salary_config.prorate_by_work_days>
                                            <label class="row-between" style="padding-top:6px;border-top:1px solid rgba(180,83,9,0.18);cursor:pointer;">
                                                <span style="font-size:11px;">"Phụ cấp & Hiệu suất cũng chia theo ngày công"</span>
                                                <input
                                                    type="checkbox"
                                                    prop:checked=move || state.get().salary_config.prorate_allowances_by_work_days
                                                    on:change=move |ev| {
                                                        let chk = event_target_checked(&ev);
                                                        state.update(|s| s.salary_config.prorate_allowances_by_work_days = chk);
                                                    }
                                                />
                                            </label>
                                        </Show>
                                    </div>

                                    <div class="choice-grid-2">
                                        <div>
                                            <label class="text-muted" style="display:block;margin-bottom:6px;font-weight:600;">
                                                "Ngày công chuẩn / tháng"
                                            </label>
                                            <div style="display:flex;gap:6px;">
                                                {[24.0, 25.0, 26.0].into_iter().map(|d| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class={move || if (state.get().salary_config.standard_work_days - d).abs() < 0.01 { "seg-btn font-mono-num is-active-dark" } else { "seg-btn font-mono-num" }}
                                                            style="flex:1;padding:6px;"
                                                            on:click=move |_| state.update(|s| s.salary_config.standard_work_days = d)
                                                        >
                                                            {format!("{}", d as i32)}
                                                        </button>
                                                    }
                                                }).collect_view()}
                                                <input
                                                    type="number"
                                                    min="1"
                                                    max="31"
                                                    class="glass-input font-mono-num"
                                                    style="width:58px;text-align:center;"
                                                    prop:value=move || format_num_clean(state.get().salary_config.standard_work_days)
                                                    on:input=move |ev| {
                                                        let val = event_target_value(&ev).parse::<f64>().unwrap_or(26.0).max(1.0);
                                                        state.update(|s| s.salary_config.standard_work_days = val);
                                                    }
                                                />
                                            </div>
                                        </div>

                                        <div>
                                            <label class="text-muted" style="display:block;margin-bottom:6px;font-weight:600;">
                                                "Số giờ làm chuẩn / ngày"
                                            </label>
                                            <div style="display:flex;gap:6px;">
                                                {[8.0, 10.0, 12.0].into_iter().map(|h| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class={move || if (state.get().salary_config.hours_per_day - h).abs() < 0.01 { "seg-btn font-mono-num is-active-dark" } else { "seg-btn font-mono-num" }}
                                                            style="flex:1;padding:6px;"
                                                            on:click=move |_| state.update(|s| s.salary_config.hours_per_day = h)
                                                        >
                                                            {format!("{}h", h as i32)}
                                                        </button>
                                                    }
                                                }).collect_view()}
                                                <input
                                                    type="number"
                                                    min="1"
                                                    max="24"
                                                    class="glass-input font-mono-num"
                                                    style="width:58px;text-align:center;"
                                                    prop:value=move || format_num_clean(state.get().salary_config.hours_per_day)
                                                    on:input=move |ev| {
                                                        let val = event_target_value(&ev).parse::<f64>().unwrap_or(8.0).max(1.0);
                                                        state.update(|s| s.salary_config.hours_per_day = val);
                                                    }
                                                />
                                            </div>
                                        </div>
                                    </div>

                                    <label class="row-between" style="padding-top:8px;border-top:1px solid rgba(15,23,42,0.08);cursor:pointer;">
                                        <span class="font-bold">"Trừ chuyên cần khi nghỉ VR / PB / KP"</span>
                                        <input
                                            type="checkbox"
                                            prop:checked=move || state.get().salary_config.deduct_attendance_on_leave
                                            on:change=move |ev| {
                                                let chk = event_target_checked(&ev);
                                                state.update(|s| s.salary_config.deduct_attendance_on_leave = chk);
                                            }
                                        />
                                    </label>
                                </div>
                            </Show>
                        </div>

                        <div class="sub-card">
                            <button
                                type="button"
                                class="sub-trigger"
                                aria-expanded=move || if open_salary_sub.get() == Some(SalarySubId::Ot) { "true" } else { "false" }
                                on:click=move |_| toggle_salary_sub(SalarySubId::Ot)
                            >
                                <span class="font-bold">"2. Hệ số % Tăng ca, Chủ nhật, Lễ & Ca đêm"</span>
                                <span style="display:inline-flex;align-items:center;gap:8px;flex-shrink:0;">
                                    <span class="font-mono-num text-muted" style="font-size:11px;font-weight:600;">
                                        {move || {
                                            let cfg = &state.get().salary_config;
                                            format!(
                                                "{}% / {}%",
                                                get_tier_percent(cfg.ot_target_key),
                                                get_tier_percent(cfg.night_ot_target_key)
                                            )
                                        }}
                                    </span>
                                    <span class=move || if open_salary_sub.get() == Some(SalarySubId::Ot) { "chevron-rot is-open" } else { "chevron-rot" }>
                                        <IconChevronDown />
                                    </span>
                                </span>
                            </button>

                            <Show when=move || open_salary_sub.get() == Some(SalarySubId::Ot)>
                                <div class="sub-body">
                                    <div class="choice-grid-2">
                                        <div>
                                            <div class="text-muted" style="font-size:11px;font-weight:600;margin-bottom:4px;">
                                                "Cột Chủ nhật nhập theo"
                                            </div>
                                            <div class="choice-grid-2">
                                                <button
                                                    type="button"
                                                    class=move || if state.get().salary_config.sunday_mode == RateInputMode::Hours { "seg-btn is-active-dark" } else { "seg-btn" }
                                                    on:click=move |_| state.update(|s| s.salary_config.sunday_mode = RateInputMode::Hours)
                                                >
                                                    "Giờ"
                                                </button>
                                                <button
                                                    type="button"
                                                    class=move || if state.get().salary_config.sunday_mode == RateInputMode::Days { "seg-btn is-active-dark" } else { "seg-btn" }
                                                    on:click=move |_| state.update(|s| s.salary_config.sunday_mode = RateInputMode::Days)
                                                >
                                                    {move || format!("Ngày ({}h)", format_num_clean(state.get().salary_config.hours_per_day))}
                                                </button>
                                            </div>
                                        </div>

                                        <div>
                                            <div class="text-muted" style="font-size:11px;font-weight:600;margin-bottom:4px;">
                                                "Cột Làm lễ nhập theo"
                                            </div>
                                            <div class="choice-grid-2">
                                                <button
                                                    type="button"
                                                    class=move || if state.get().salary_config.holiday_mode == RateInputMode::Hours { "seg-btn is-active-dark" } else { "seg-btn" }
                                                    on:click=move |_| state.update(|s| s.salary_config.holiday_mode = RateInputMode::Hours)
                                                >
                                                    "Giờ"
                                                </button>
                                                <button
                                                    type="button"
                                                    class=move || if state.get().salary_config.holiday_mode == RateInputMode::Days { "seg-btn is-active-dark" } else { "seg-btn" }
                                                    on:click=move |_| state.update(|s| s.salary_config.holiday_mode = RateInputMode::Days)
                                                >
                                                    {move || format!("Ngày ({}h)", format_num_clean(state.get().salary_config.hours_per_day))}
                                                </button>
                                            </div>
                                        </div>
                                    </div>

                                    <div style="display:flex;flex-direction:column;gap:6px;">
                                        <div class="text-muted" style="font-size:11px;font-weight:700;">"Ca ngày (bấm để chọn %)"</div>
                                        {render_ot_picker(OtPickerId::OtTargetKey, "Tăng ca ngày thường", false)}
                                        {render_ot_picker(OtPickerId::SundayTargetKey, "Làm Chủ nhật", false)}
                                        {render_ot_picker(OtPickerId::HolidayTargetKey, "Làm ngày Lễ", false)}
                                    </div>

                                    <div style="display:flex;flex-direction:column;gap:6px;padding-top:8px;border-top:1px solid rgba(15,23,42,0.08);">
                                        <label class="row-between" style="cursor:pointer;">
                                            <span class="font-bold" style="color:#1e1b4b;">
                                                {move || format!("Tự cộng Phụ cấp ca đêm 30% ({}h/đêm)", format_num_clean(state.get().salary_config.hours_per_day))}
                                            </span>
                                            <input
                                                type="checkbox"
                                                prop:checked=move || state.get().salary_config.enable_auto_night_allowance
                                                on:change=move |ev| {
                                                    let chk = event_target_checked(&ev);
                                                    state.update(|s| s.salary_config.enable_auto_night_allowance = chk);
                                                }
                                            />
                                        </label>
                                        <div style="font-size:11px;font-weight:700;color:#312e81;">"Ca đêm (bấm để chọn %)"</div>
                                        {render_ot_picker(OtPickerId::NightOtTargetKey, "Tăng ca Ca đêm", true)}
                                        {render_ot_picker(OtPickerId::NightSundayTargetKey, "Chủ nhật Ca đêm", true)}
                                        {render_ot_picker(OtPickerId::NightHolidayTargetKey, "Làm lễ Ca đêm", true)}
                                    </div>
                                </div>
                            </Show>
                        </div>

                        <div class="sub-card">
                            <button
                                type="button"
                                class="sub-trigger"
                                aria-expanded=move || if open_salary_sub.get() == Some(SalarySubId::Income) { "true" } else { "false" }
                                on:click=move |_| toggle_salary_sub(SalarySubId::Income)
                            >
                                <span class="font-bold">"3. Mức lương, phụ cấp & tiền cơm"</span>
                                <span style="display:inline-flex;align-items:center;gap:8px;flex-shrink:0;">
                                    <span class="font-mono-num text-muted" style="font-size:11px;font-weight:600;">
                                        {move || {
                                            let c = &state.get().salary_config;
                                            let pc = c.hieu_suat + c.chuyen_can + c.ho_tro_di_lai + c.ho_tro_nha_o
                                                + c.phu_cap_ky_nang + c.phu_cap_cv + c.phu_cap_trach_nhiem
                                                + c.tro_cap_sinh_hoat + c.lien_lac + c.tham_nien;
                                            format!("CB {} · PC {}", format_vnd_f64(c.luong_cb), format_vnd_f64(pc))
                                        }}
                                    </span>
                                    <span class=move || if open_salary_sub.get() == Some(SalarySubId::Income) { "chevron-rot is-open" } else { "chevron-rot" }>
                                        <IconChevronDown />
                                    </span>
                                </span>
                            </button>

                            <Show when=move || open_salary_sub.get() == Some(SalarySubId::Income)>
                                <div class="sub-body">
                                    <div class="choice-grid-2">
                                        {income_fields.into_iter().map(|(field, label)| {
                                            view! {
                                                <div>
                                                    <label class="text-muted" style="display:block;font-size:11px;font-weight:600;margin-bottom:4px;">
                                                        {label}
                                                    </label>
                                                    <input
                                                        type="text"
                                                        inputmode="numeric"
                                                        class="glass-input font-mono-num"
                                                        style="text-align:right;"
                                                        placeholder="0"
                                                        prop:value=move || {
                                                            let v = get_int_field(field).round() as i64;
                                                            if v > 0 { format_vnd_full(v) } else { String::new() }
                                                        }
                                                        on:input=move |ev| set_int_field(field, event_target_value(&ev))
                                                    />
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            </Show>
                        </div>

                        <div class="sub-card">
                            <button
                                type="button"
                                class="sub-trigger"
                                aria-expanded=move || if open_salary_sub.get() == Some(SalarySubId::Deduction) { "true" } else { "false" }
                                on:click=move |_| toggle_salary_sub(SalarySubId::Deduction)
                            >
                                <span class="font-bold">"4. Bảo hiểm, Công đoàn & Khấu trừ"</span>
                                <span style="display:inline-flex;align-items:center;gap:8px;flex-shrink:0;">
                                    <span class="font-mono-num text-muted" style="font-size:11px;font-weight:600;">
                                        {move || {
                                            let c = &state.get().salary_config;
                                            let bh = if c.enable_insurance { "BH 10.5%" } else { "Tắt BH" };
                                            format!("{bh} · CĐ {}", format_vnd_f64(c.cong_doan))
                                        }}
                                    </span>
                                    <span class=move || if open_salary_sub.get() == Some(SalarySubId::Deduction) { "chevron-rot is-open" } else { "chevron-rot" }>
                                        <IconChevronDown />
                                    </span>
                                </span>
                            </button>

                            <Show when=move || open_salary_sub.get() == Some(SalarySubId::Deduction)>
                                <div class="sub-body">
                                    <label class="row-between" style="cursor:pointer;">
                                        <span class="font-bold">"Trừ BHXH, YT, TN (10.5%)"</span>
                                        <input
                                            type="checkbox"
                                            prop:checked=move || state.get().salary_config.enable_insurance
                                            on:change=move |ev| {
                                                let chk = event_target_checked(&ev);
                                                state.update(|s| s.salary_config.enable_insurance = chk);
                                            }
                                        />
                                    </label>

                                    <Show when=move || state.get().salary_config.enable_insurance>
                                        <label class="row-between" style="padding-left:12px;cursor:pointer;">
                                            <span class="text-muted">"Mức đóng BHXH tự động bằng Lương CB"</span>
                                            <input
                                                type="checkbox"
                                                prop:checked=move || state.get().salary_config.insurance_use_base_salary
                                                on:change=move |ev| {
                                                    let chk = event_target_checked(&ev);
                                                    state.update(|s| s.salary_config.insurance_use_base_salary = chk);
                                                }
                                            />
                                        </label>
                                    </Show>

                                    <label class="row-between" style="cursor:pointer;">
                                        <span class="font-bold">"Truy thu BHYT 4.5%"</span>
                                        <input
                                            type="checkbox"
                                            prop:checked=move || state.get().salary_config.enable_truy_bhyt
                                            on:change=move |ev| {
                                                let chk = event_target_checked(&ev);
                                                state.update(|s| s.salary_config.enable_truy_bhyt = chk);
                                            }
                                        />
                                    </label>

                                    <div class="choice-grid-2" style="padding-top:8px;border-top:1px solid rgba(15,23,42,0.08);">
                                        <Show when=move || {
                                            let c = &state.get().salary_config;
                                            c.enable_insurance && !c.insurance_use_base_salary
                                        }>
                                            <div>
                                                <label class="text-muted" style="display:block;font-size:11px;font-weight:600;margin-bottom:4px;">
                                                    "Mức lương đóng BHXH riêng"
                                                </label>
                                                <input
                                                    type="text"
                                                    inputmode="numeric"
                                                    class="glass-input font-mono-num"
                                                    style="text-align:right;"
                                                    placeholder="0"
                                                    prop:value=move || {
                                                        let v = get_int_field(IntConfigField::InsuranceBase).round() as i64;
                                                        if v > 0 { format_vnd_full(v) } else { String::new() }
                                                    }
                                                    on:input=move |ev| set_int_field(IntConfigField::InsuranceBase, event_target_value(&ev))
                                                />
                                            </div>
                                        </Show>

                                        {deduction_fields.into_iter().map(|(field, label)| {
                                            view! {
                                                <div>
                                                    <label class="text-muted" style="display:block;font-size:11px;font-weight:600;margin-bottom:4px;">
                                                        {label}
                                                    </label>
                                                    <input
                                                        type="text"
                                                        inputmode="numeric"
                                                        class="glass-input font-mono-num"
                                                        style="text-align:right;"
                                                        placeholder="0"
                                                        prop:value=move || {
                                                            let v = get_int_field(field).round() as i64;
                                                            if v > 0 { format_vnd_full(v) } else { String::new() }
                                                        }
                                                        on:input=move |ev| set_int_field(field, event_target_value(&ev))
                                                    />
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            </Show>
                        </div>

                        <div class="sub-card">
                            <button
                                type="button"
                                class="sub-trigger"
                                aria-expanded=move || if open_salary_sub.get() == Some(SalarySubId::Preview) { "true" } else { "false" }
                                on:click=move |_| toggle_salary_sub(SalarySubId::Preview)
                            >
                                <span class="font-bold">
                                    {move || {
                                        let (y, m) = parse_ym(&state.get().current_month);
                                        format!("5. Tóm tắt đồng bộ Phiếu lương ({m:02}/{y})")
                                    }}
                                </span>
                                <span style="display:inline-flex;align-items:center;gap:8px;flex-shrink:0;">
                                    <span class="font-mono-num text-success font-extrabold" style="font-size:11px;">
                                        {move || format!("{} đ", format_vnd_full(payslip.get().thuc_lanh))}
                                    </span>
                                    <span class=move || if open_salary_sub.get() == Some(SalarySubId::Preview) { "chevron-rot is-open" } else { "chevron-rot" }>
                                        <IconChevronDown />
                                    </span>
                                </span>
                            </button>

                            <Show when=move || open_salary_sub.get() == Some(SalarySubId::Preview)>
                                <div class="sub-body">
                                    <div style="background:rgba(15,23,42,0.03);border-radius:14px;padding:10px 12px;">
                                        <div class="stats-row">
                                            <span class="text-muted">"Lương 1 ngày công"</span>
                                            <span class="font-mono-num font-bold">
                                                {move || format!("{} đ", format_vnd_f64(payslip.get().daily_base))}
                                            </span>
                                        </div>
                                        <div class="stats-row">
                                            <span class="text-muted">"Lương 1 giờ · Tăng ca 150%"</span>
                                            <span class="font-mono-num font-bold">
                                                {move || {
                                                    let h = payslip.get().hourly_base;
                                                    format!("{} đ · {} đ/h", format_vnd_f64(h), format_vnd_f64(h * 1.5))
                                                }}
                                            </span>
                                        </div>
                                        <div class="stats-row">
                                            <span class="text-muted">"BHXH, YT, TN (10.5%)"</span>
                                            <span class="font-mono-num font-bold">
                                                {move || {
                                                    let c = &state.get().salary_config;
                                                    if c.enable_insurance {
                                                        let base = if c.insurance_use_base_salary { c.luong_cb } else { c.insurance_base };
                                                        format!("{} đ", format_vnd_f64(base * 0.105))
                                                    } else {
                                                        "0 đ (đang tắt)".to_string()
                                                    }
                                                }}
                                            </span>
                                        </div>
                                        <div class="stats-row">
                                            <span class="font-bold">
                                                {move || {
                                                    let st = state.get();
                                                    let t = totals.get();
                                                    format!(
                                                        "Thực lãnh hiện tại ({}/{} công)",
                                                        format_num_clean(t.paid_days),
                                                        format_num_clean(st.salary_config.standard_work_days)
                                                    )
                                                }}
                                            </span>
                                            <span class="font-mono-num text-success font-extrabold">
                                                {move || format!("{} đ", format_vnd_full(payslip.get().thuc_lanh))}
                                            </span>
                                        </div>
                                    </div>
                                    <button
                                        type="button"
                                        class="primary-glass-cta"
                                        style="width:100%;min-height:42px;"
                                        on:click=move |_| {
                                            open_section.set(None);
                                            state.update(|s| s.active_tab = TabId::Salary);
                                        }
                                    >
                                        {move || {
                                            let (y, m) = parse_ym(&state.get().current_month);
                                            format!("Mở Phiếu lương tháng {m:02}/{y}")
                                        }}
                                    </button>
                                </div>
                            </Show>
                        </div>
                    </div>
                </Show>
            </section>

            <section class="accordion-card">
                <button
                    type="button"
                    class="accordion-trigger"
                    aria-expanded=move || if open_section.get() == Some(SettingsSectionId::Backup) { "true" } else { "false" }
                    on:click=move |_| toggle_section(SettingsSectionId::Backup)
                >
                    <div style="display:flex;align-items:center;gap:12px;min-width:0;">
                        <div class="section-icon-box" style="background:rgba(15,23,42,0.88);color:#ffffff;">
                            <IconDatabase />
                        </div>
                        <div style="min-width:0;">
                            <h2 style="margin:0;font-size:15px;font-weight:800;">
                                "Sao lưu & Chuyển dữ liệu"
                            </h2>
                            <p class="text-muted truncate" style="margin:3px 0 0;font-size:12px;">
                                {move || format!("Đang lưu {} ngày công · Xuất/nhập JSON & Gmail", state.get().grid_data.len())}
                            </p>
                        </div>
                    </div>
                    <span class=move || if open_section.get() == Some(SettingsSectionId::Backup) { "chevron-rot is-open" } else { "chevron-rot" }>
                        <IconChevronDown class="icon-md" />
                    </span>
                </button>

                <Show when=move || open_section.get() == Some(SettingsSectionId::Backup)>
                    <div class="accordion-body">
                        <div class="sub-card">
                            <button
                                type="button"
                                class="sub-trigger"
                                aria-expanded=move || if open_backup_sub.get() == Some(BackupSubId::Json) { "true" } else { "false" }
                                on:click=move |_| toggle_backup_sub(BackupSubId::Json)
                            >
                                <span class="font-bold">"1. Chuyển dữ liệu bằng file (.json)"</span>
                                <span style="display:inline-flex;align-items:center;gap:8px;flex-shrink:0;">
                                    <span class="font-mono-num text-muted" style="font-size:11px;font-weight:600;">
                                        {move || format!("{} ngày", state.get().grid_data.len())}
                                    </span>
                                    <span class=move || if open_backup_sub.get() == Some(BackupSubId::Json) { "chevron-rot is-open" } else { "chevron-rot" }>
                                        <IconChevronDown />
                                    </span>
                                </span>
                            </button>
                            <Show when=move || open_backup_sub.get() == Some(BackupSubId::Json)>
                                <div class="sub-body">
                                    <p class="text-muted" style="margin:0;">
                                        "Xuất file để sao lưu hoặc chuyển toàn bộ bảng công và mức lương sang máy khác."
                                    </p>
                                    <div class="choice-grid-2">
                                        <button
                                            type="button"
                                            class="seg-btn is-active-dark"
                                            style="min-height:44px;"
                                            on:click=handle_export_json
                                        >
                                            <IconDownload />
                                            <span>"Xuất file JSON"</span>
                                        </button>
                                        <label class="seg-btn" style="min-height:44px;cursor:pointer;">
                                            <IconUpload />
                                            <span>"Nhập file JSON"</span>
                                            <input
                                                type="file"
                                                accept=".json,application/json"
                                                style="display:none;"
                                                on:change=handle_import_file
                                            />
                                        </label>
                                    </div>
                                </div>
                            </Show>
                        </div>

                        <div class="sub-card">
                            <button
                                type="button"
                                class="sub-trigger"
                                aria-expanded=move || if open_backup_sub.get() == Some(BackupSubId::Gmail) { "true" } else { "false" }
                                on:click=move |_| toggle_backup_sub(BackupSubId::Gmail)
                            >
                                <span class="font-bold">"2. Gửi bản sao lưu qua Gmail"</span>
                                <span style="display:inline-flex;align-items:center;gap:8px;flex-shrink:0;max-width:45%;">
                                    <span class="font-mono-num text-muted truncate" style="font-size:11px;font-weight:600;">
                                        {move || {
                                            let st = &state.get().settings;
                                            if !st.last_gmail_backup.is_empty() {
                                                st.last_gmail_backup.clone()
                                            } else if !st.gmail_email.is_empty() {
                                                st.gmail_email.clone()
                                            } else {
                                                "Chưa gửi".to_string()
                                            }
                                        }}
                                    </span>
                                    <span class=move || if open_backup_sub.get() == Some(BackupSubId::Gmail) { "chevron-rot is-open" } else { "chevron-rot" }>
                                        <IconChevronDown />
                                    </span>
                                </span>
                            </button>
                            <Show when=move || open_backup_sub.get() == Some(BackupSubId::Gmail)>
                                <div class="sub-body">
                                    <input
                                        type="email"
                                        class="glass-input"
                                        placeholder="Nhập Gmail của bạn (vd: tenban@gmail.com)"
                                        prop:value=move || state.get().settings.gmail_email
                                        on:input=move |ev| {
                                            let val = event_target_value(&ev).trim().to_string();
                                            state.update(|s| s.settings.gmail_email = val);
                                        }
                                    />
                                    <div style="display:flex;gap:8px;">
                                        <a
                                            href=move || {
                                                let st = state.get();
                                                let t = totals.get();
                                                let to = st.settings.gmail_email.trim();
                                                let subject = format!("Sao lưu chấm công tháng {} ({})", st.current_month, today_str());
                                                let body = build_gmail_body_text(&st, &t);
                                                format!(
                                                    "https://mail.google.com/mail/?view=cm&fs=1&to={}&su={}&body={}",
                                                    encode_uri_component(to),
                                                    encode_uri_component(&subject),
                                                    encode_uri_component(&body)
                                                )
                                            }
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            class="seg-btn"
                                            style="flex:1;min-height:44px;background:#e11d48;border-color:#e11d48;color:#ffffff;text-decoration:none;"
                                            on:click=move |_| {
                                                let stamp = now_stamp();
                                                state.update(|s| s.settings.last_gmail_backup = stamp);
                                                on_toast.run("Đang mở Gmail để gửi sao lưu".to_string());
                                            }
                                        >
                                            <IconMail />
                                            <span>"Gửi qua Gmail"</span>
                                        </a>
                                        <button
                                            type="button"
                                            class="seg-btn"
                                            style="min-height:44px;"
                                            on:click=move |_| {
                                                let st = state.get_untracked();
                                                let t = totals.get_untracked();
                                                let txt = build_gmail_body_text(&st, &t);
                                                if copy_to_clipboard(&txt) {
                                                    on_toast.run("Đã sao chép nội dung sao lưu".to_string());
                                                } else {
                                                    on_toast.run("Trình duyệt không hỗ trợ sao chép".to_string());
                                                }
                                            }
                                        >
                                            <IconCopy />
                                            <span>"Sao chép"</span>
                                        </button>
                                    </div>
                                </div>
                            </Show>
                        </div>

                        <div class="sub-card">
                            <button
                                type="button"
                                class="sub-trigger"
                                aria-expanded=move || if open_backup_sub.get() == Some(BackupSubId::Leave) { "true" } else { "false" }
                                on:click=move |_| toggle_backup_sub(BackupSubId::Leave)
                            >
                                <span class="font-bold">"3. Số ngày phép năm (PN) trong năm"</span>
                                <span style="display:inline-flex;align-items:center;gap:8px;flex-shrink:0;">
                                    <span class="font-mono-num text-muted" style="font-size:11px;font-weight:600;">
                                        {move || format!("{} ngày/năm", state.get().settings.annual_leave_total)}
                                    </span>
                                    <span class=move || if open_backup_sub.get() == Some(BackupSubId::Leave) { "chevron-rot is-open" } else { "chevron-rot" }>
                                        <IconChevronDown />
                                    </span>
                                </span>
                            </button>
                            <Show when=move || open_backup_sub.get() == Some(BackupSubId::Leave)>
                                <div class="sub-body">
                                    <div class="row-between">
                                        <span class="text-muted">"Dùng để theo dõi số ngày phép năm còn lại"</span>
                                        <input
                                            type="number"
                                            min="0"
                                            max="30"
                                            class="glass-input font-mono-num"
                                            style="width:84px;text-align:center;"
                                            prop:value=move || state.get().settings.annual_leave_total.to_string()
                                            on:input=move |ev| {
                                                let val = event_target_value(&ev).parse::<u32>().unwrap_or(0);
                                                state.update(|s| s.settings.annual_leave_total = val);
                                            }
                                        />
                                    </div>
                                </div>
                            </Show>
                        </div>
                    </div>
                </Show>
            </section>

            <section class="accordion-card">
                <button
                    type="button"
                    class="accordion-trigger"
                    aria-expanded=move || if open_section.get() == Some(SettingsSectionId::Reminder) { "true" } else { "false" }
                    on:click=move |_| toggle_section(SettingsSectionId::Reminder)
                >
                    <div style="display:flex;align-items:center;gap:12px;min-width:0;">
                        <div
                            class="section-icon-box"
                            style=move || {
                                if state.get().settings.reminder_enabled {
                                    "background:#16a34a;color:#ffffff;"
                                } else {
                                    "background:rgba(148,163,184,0.22);color:#475569;"
                                }
                            }
                        >
                            <IconBell />
                        </div>
                        <div style="min-width:0;">
                            <h2 style="margin:0;font-size:15px;font-weight:800;">
                                "Thông báo nhắc chấm công"
                            </h2>
                            <p class="text-muted truncate" style="margin:3px 0 0;font-size:12px;">
                                {move || {
                                    let st = &state.get().settings;
                                    if st.reminder_enabled {
                                        format!("Đang bật · Nhắc lúc {}", st.reminder_time)
                                    } else {
                                        "Đang tắt · Bật để nhắc tích công hàng ngày".to_string()
                                    }
                                }}
                            </p>
                        </div>
                    </div>
                    <span class=move || if open_section.get() == Some(SettingsSectionId::Reminder) { "chevron-rot is-open" } else { "chevron-rot" }>
                        <IconChevronDown class="icon-md" />
                    </span>
                </button>

                <Show when=move || open_section.get() == Some(SettingsSectionId::Reminder)>
                    <div class="accordion-body">
                        <div class="sub-card">
                            <div class="sub-trigger">
                                <span class="font-bold">"Bật thông báo nhắc hàng ngày"</span>
                                <label class="ios-switch" style="cursor:pointer;">
                                    <input
                                        type="checkbox"
                                        aria-label="Bật tắt thông báo nhắc chấm công"
                                        prop:checked=move || state.get().settings.reminder_enabled
                                        on:change=move |ev| {
                                            let checked = event_target_checked(&ev);
                                            state.update(|s| s.settings.reminder_enabled = checked);
                                            if checked {
                                                request_notification_permission();
                                                let t = state.get_untracked().settings.reminder_time;
                                                on_toast.run(format!("Đã bật nhắc chấm công lúc {t}"));
                                            } else {
                                                on_toast.run("Đã tắt nhắc chấm công".to_string());
                                            }
                                        }
                                    />
                                    <span class="ios-switch-track"></span>
                                </label>
                            </div>
                        </div>

                        <div class="sub-card">
                            <button
                                type="button"
                                class="sub-trigger"
                                aria-expanded=move || if open_reminder_sub.get() == Some(ReminderSubId::Schedule) { "true" } else { "false" }
                                on:click=move |_| toggle_reminder_sub(ReminderSubId::Schedule)
                            >
                                <span class="font-bold">"1. Giờ nhắc & Lịch lặp lại"</span>
                                <span style="display:inline-flex;align-items:center;gap:8px;flex-shrink:0;">
                                    <span class="font-mono-num text-muted" style="font-size:11px;font-weight:600;">
                                        {move || {
                                            let st = &state.get().settings;
                                            let days_lbl = if st.reminder_days == ReminderDays::Workdays { "T2–T7" } else { "Cả tuần" };
                                            format!("{} · {days_lbl}", st.reminder_time)
                                        }}
                                    </span>
                                    <span class=move || if open_reminder_sub.get() == Some(ReminderSubId::Schedule) { "chevron-rot is-open" } else { "chevron-rot" }>
                                        <IconChevronDown />
                                    </span>
                                </span>
                            </button>

                            <Show when=move || open_reminder_sub.get() == Some(ReminderSubId::Schedule)>
                                <div class="sub-body">
                                    <div>
                                        <div class="row-between" style="margin-bottom:6px;">
                                            <label class="font-bold">"Giờ nhắc"</label>
                                            <span class="text-muted" style="font-size:11px;">"Chọn nhanh hoặc tự nhập"</span>
                                        </div>
                                        <div style="display:flex;flex-wrap:wrap;gap:6px;">
                                            {["17:00", "17:30", "18:00", "20:00"].into_iter().map(|preset| {
                                                view! {
                                                    <button
                                                        type="button"
                                                        class=move || if state.get().settings.reminder_time == preset { "seg-btn font-mono-num is-active-dark" } else { "seg-btn font-mono-num" }
                                                        on:click=move |_| state.update(|s| s.settings.reminder_time = preset.to_string())
                                                    >
                                                        {preset}
                                                    </button>
                                                }
                                            }).collect_view()}
                                            <input
                                                type="time"
                                                class="glass-input font-mono-num"
                                                style="flex:1;min-width:110px;"
                                                prop:value=move || state.get().settings.reminder_time
                                                on:input=move |ev| {
                                                    let v = event_target_value(&ev);
                                                    let next = if v.is_empty() { "17:30".to_string() } else { v };
                                                    state.update(|s| s.settings.reminder_time = next);
                                                }
                                            />
                                        </div>
                                    </div>

                                    <div>
                                        <div class="font-bold" style="margin-bottom:6px;">"Lịch lặp lại"</div>
                                        <div class="choice-grid-2">
                                            <button
                                                type="button"
                                                class=move || if state.get().settings.reminder_days == ReminderDays::Workdays { "seg-btn is-active" } else { "seg-btn" }
                                                style=move || if state.get().settings.reminder_days == ReminderDays::Workdays { "background:#16a34a;border-color:#16a34a;color:#ffffff;" } else { "" }
                                                on:click=move |_| state.update(|s| s.settings.reminder_days = ReminderDays::Workdays)
                                            >
                                                "Thứ 2 – Thứ 7"
                                            </button>
                                            <button
                                                type="button"
                                                class=move || if state.get().settings.reminder_days == ReminderDays::Everyday { "seg-btn is-active" } else { "seg-btn" }
                                                style=move || if state.get().settings.reminder_days == ReminderDays::Everyday { "background:#16a34a;border-color:#16a34a;color:#ffffff;" } else { "" }
                                                on:click=move |_| state.update(|s| s.settings.reminder_days = ReminderDays::Everyday)
                                            >
                                                "Hàng ngày (cả CN)"
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            </Show>
                        </div>

                        <div class="sub-card">
                            <button
                                type="button"
                                class="sub-trigger"
                                aria-expanded=move || if open_reminder_sub.get() == Some(ReminderSubId::Test) { "true" } else { "false" }
                                on:click=move |_| toggle_reminder_sub(ReminderSubId::Test)
                            >
                                <span class="font-bold">"2. Kiểm tra thông báo trên máy"</span>
                                <span class=move || if open_reminder_sub.get() == Some(ReminderSubId::Test) { "chevron-rot is-open" } else { "chevron-rot" }>
                                    <IconChevronDown />
                                </span>
                            </button>
                            <Show when=move || open_reminder_sub.get() == Some(ReminderSubId::Test)>
                                <div class="sub-body">
                                    <div class="text-muted">
                                        {match notification_permission_status() {
                                            "granted" => "Trình duyệt đã cho phép thông báo",
                                            "denied" => "Thông báo trình duyệt đang bị chặn — vẫn nhắc trong ứng dụng",
                                            "unsupported" => "Thiết bị sẽ nhận nhắc nhở trực tiếp trong ứng dụng",
                                            _ => "Bấm \"Gửi thông báo thử ngay\" để cấp quyền thông báo trên máy",
                                        }}
                                    </div>
                                    <button
                                        type="button"
                                        class="seg-btn"
                                        style="width:100%;min-height:44px;background:rgba(209,250,229,0.75);color:#065f46;"
                                        on:click=move |_| on_test_reminder.run(())
                                    >
                                        "Gửi thông báo thử ngay"
                                    </button>
                                </div>
                            </Show>
                        </div>
                    </div>
                </Show>
            </section>

            <Show when=move || confirm_import.get().is_some()>
                <div class="modal-overlay" on:click=move |_| confirm_import.set(None)>
                    <div class="modal-sheet" on:click=move |ev| ev.stop_propagation()>
                        <div class="sheet-grabber"></div>
                        <h3 style="margin:0;font-size:15px;font-weight:800;">"Nhập dữ liệu"</h3>
                        <p class="text-xs text-muted" style="margin:0;line-height:1.5;">
                            "Dữ liệu mới sẽ thay thế dữ liệu bảng công và cấu hình hiện tại. Bạn có muốn tiếp tục?"
                        </p>
                        <div class="choice-grid-2">
                            <button
                                type="button"
                                class="seg-btn"
                                style="min-height:44px;"
                                on:click=move |_| confirm_import.set(None)
                            >
                                "Không"
                            </button>
                            <button
                                type="button"
                                class="seg-btn"
                                style="min-height:44px;background:#e11d48;border-color:#e11d48;color:#ffffff;"
                                on:click=move |_| {
                                    if let Some(imported) = confirm_import.get_untracked() {
                                        state.update(|s| {
                                            s.grid_data = imported.grid_data;
                                            if let Some(st) = imported.settings {
                                                s.settings = st;
                                            }
                                            if let Some(sc) = imported.salary_config {
                                                s.salary_config = sc;
                                            }
                                            if let Some(mp) = imported.monthly_payslips {
                                                s.monthly_payslips = mp;
                                            }
                                        });
                                        confirm_import.set(None);
                                        on_toast.run("Đã nhập dữ liệu thành công".to_string());
                                    }
                                }
                            >
                                "Đồng ý"
                            </button>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}
