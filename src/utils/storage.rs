use crate::types::{
    AppSettings, AppState, GridDataMap, GridDayCell, LeaveCode, MonthTotals, MonthlyPayslipInput,
    OtRateKey, PayslipLineKey, SalaryConfig, TabId, WorkShift,
};
use crate::utils::vn_holidays::{days_in_month_gregorian, weekday_of};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wasm_bindgen::JsCast;

pub const STORAGE_KEY: &str = "cham_cong_doc_v2";

pub fn today_str() -> String {
    let d = js_sys::Date::new_0();
    let y = d.get_full_year();
    let m = d.get_month() + 1;
    let day = d.get_date();
    format!("{y:04}-{m:02}-{day:02}")
}

pub fn offset_date_str(days_offset: i32) -> String {
    let now_ms = js_sys::Date::new_0().get_time();
    let target = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(
        now_ms + (days_offset as f64) * 86_400_000.0,
    ));
    let y = target.get_full_year();
    let m = target.get_month() + 1;
    let day = target.get_date();
    format!("{y:04}-{m:02}-{day:02}")
}

pub fn now_hhmm() -> (String, usize) {
    let d = js_sys::Date::new_0();
    let hh = d.get_hours();
    let mm = d.get_minutes();
    let wd = d.get_day() as usize;
    (format!("{hh:02}:{mm:02}"), wd)
}

pub fn now_stamp() -> String {
    let d = js_sys::Date::new_0();
    format!(
        "{:02}:{:02} {:02}/{:02}/{}",
        d.get_hours(),
        d.get_minutes(),
        d.get_date(),
        d.get_month() + 1,
        d.get_full_year()
    )
}

pub fn now_iso_approx() -> String {
    js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_else(today_str)
}

pub fn parse_ym(ym: &str) -> (i32, u32) {
    let mut parts = ym.split('-');
    let y = parts
        .next()
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(2026);
    let m = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|&m| (1..=12).contains(&m))
        .unwrap_or(1);
    (y, m)
}

pub fn shift_month(ym: &str, delta: i32) -> String {
    let (y, m) = parse_ym(ym);
    let total_months = y * 12 + (m as i32 - 1) + delta;
    let ny = total_months.div_euclid(12);
    let nm = total_months.rem_euclid(12) + 1;
    format!("{ny:04}-{nm:02}")
}

pub fn format_vi_date(date_str: &str) -> String {
    let parts: Vec<&str> = date_str.split('-').collect();
    if parts.len() != 3 {
        return date_str.to_string();
    }
    let y = parts[0].parse::<i32>().unwrap_or(2026);
    let m = parts[1].parse::<u32>().unwrap_or(1);
    let d = parts[2].parse::<u32>().unwrap_or(1);
    const DAYS: [&str; 7] = [
        "Chủ Nhật",
        "Thứ Hai",
        "Thứ Ba",
        "Thứ Tư",
        "Thứ Năm",
        "Thứ Sáu",
        "Thứ Bảy",
    ];
    let wd = weekday_of(y, m, d);
    format!("{}, {d:02}/{m:02}/{y}", DAYS[wd])
}

pub fn create_sample_grid_data() -> GridDataMap {
    let mut map = GridDataMap::new();
    map.insert(
        offset_date_str(-3),
        GridDayCell {
            work: "1".to_string(),
            ot: String::new(),
            sun: String::new(),
            holiday: String::new(),
            shift: None,
        },
    );
    map.insert(
        offset_date_str(-2),
        GridDayCell {
            work: "1".to_string(),
            ot: "2".to_string(),
            sun: String::new(),
            holiday: String::new(),
            shift: None,
        },
    );
    map.insert(
        offset_date_str(-1),
        GridDayCell {
            work: "0.5".to_string(),
            ot: String::new(),
            sun: String::new(),
            holiday: String::new(),
            shift: None,
        },
    );
    map
}

pub fn create_default_state() -> AppState {
    let today = today_str();
    AppState {
        settings: AppSettings::default(),
        salary_config: SalaryConfig::default(),
        monthly_payslips: BTreeMap::new(),
        current_month: today.chars().take(7).collect(),
        active_tab: TabId::Grid,
        grid_data: create_sample_grid_data(),
    }
}

fn migrate_monthly_payslips_json(val: &serde_json::Value) -> BTreeMap<String, MonthlyPayslipInput> {
    let mut result = BTreeMap::new();
    let Some(obj) = val.as_object() else {
        return result;
    };
    for (month, entry) in obj {
        let mut input = MonthlyPayslipInput::default();
        if let Some(overrides) = entry.get("overrides").and_then(|v| v.as_object()) {
            for (k, num_val) in overrides {
                if let Some(n) = num_val.as_f64() {
                    let mapped_key = OtRateKey::from_str_migrated(k)
                        .map(|o| o.to_line_key())
                        .or_else(|| serde_json::from_value::<PayslipLineKey>(serde_json::Value::String(k.clone())).ok());
                    if let Some(pk) = mapped_key {
                        input.overrides.insert(pk, n);
                    }
                }
            }
        }
        if let Some(hours) = entry.get("hours").and_then(|v| v.as_object()) {
            for (k, num_val) in hours {
                if let Some(n) = num_val.as_f64() {
                    if let Some(ok) = OtRateKey::from_str_migrated(k) {
                        input.hours.insert(ok, n);
                    }
                }
            }
        }
        result.insert(month.clone(), input);
    }
    result
}

pub fn load_state() -> AppState {
    let fallback = create_default_state();
    let storage = web_sys::window().and_then(|w| w.local_storage().ok().flatten());
    let Some(storage) = storage else {
        return fallback;
    };
    let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) else {
        return fallback;
    };
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return fallback;
    };

    let active_tab = parsed
        .get("activeTab")
        .and_then(|v| serde_json::from_value::<TabId>(v.clone()).ok())
        .unwrap_or(TabId::Grid);

    let settings = parsed
        .get("settings")
        .and_then(|v| serde_json::from_value::<AppSettings>(v.clone()).ok())
        .unwrap_or_default();

    let mut salary_config = parsed
        .get("salaryConfig")
        .and_then(|v| serde_json::from_value::<SalaryConfig>(v.clone()).ok())
        .unwrap_or_default();

    if let Some(raw_salary) = parsed.get("salaryConfig").and_then(|v| v.as_object()) {
        if let Some(k) = raw_salary.get("otTargetKey").and_then(|v| v.as_str()) {
            if let Some(ok) = OtRateKey::from_str_migrated(k) {
                salary_config.ot_target_key = ok;
            }
        }
        if let Some(k) = raw_salary.get("sundayTargetKey").and_then(|v| v.as_str()) {
            if let Some(ok) = OtRateKey::from_str_migrated(k) {
                salary_config.sunday_target_key = ok;
            }
        }
        if let Some(k) = raw_salary.get("holidayTargetKey").and_then(|v| v.as_str()) {
            if let Some(ok) = OtRateKey::from_str_migrated(k) {
                salary_config.holiday_target_key = ok;
            }
        }
        if let Some(k) = raw_salary.get("nightOtTargetKey").and_then(|v| v.as_str()) {
            if let Some(ok) = OtRateKey::from_str_migrated(k) {
                salary_config.night_ot_target_key = ok;
            }
        }
        if let Some(k) = raw_salary.get("nightSundayTargetKey").and_then(|v| v.as_str()) {
            if let Some(ok) = OtRateKey::from_str_migrated(k) {
                salary_config.night_sunday_target_key = ok;
            }
        }
        if let Some(k) = raw_salary.get("nightHolidayTargetKey").and_then(|v| v.as_str()) {
            if let Some(ok) = OtRateKey::from_str_migrated(k) {
                salary_config.night_holiday_target_key = ok;
            }
        }
    }

    let monthly_payslips = parsed
        .get("monthlyPayslips")
        .map(migrate_monthly_payslips_json)
        .unwrap_or_default();

    let current_month = parsed
        .get("currentMonth")
        .and_then(|v| v.as_str())
        .filter(|s| s.len() == 7 && s.contains('-'))
        .map(|s| s.to_string())
        .unwrap_or_else(|| fallback.current_month.clone());

    let grid_data = parsed
        .get("gridData")
        .and_then(|v| serde_json::from_value::<GridDataMap>(v.clone()).ok())
        .unwrap_or_else(create_sample_grid_data);

    AppState {
        settings,
        salary_config,
        monthly_payslips,
        current_month,
        active_tab,
        grid_data,
    }
}

pub fn save_state(state: &AppState) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        if let Ok(json) = serde_json::to_string(state) {
            let _ = storage.set_item(STORAGE_KEY, &json);
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupPayload {
    pub app: String,
    pub version: u32,
    pub exported_at: String,
    pub settings: AppSettings,
    pub salary_config: SalaryConfig,
    pub monthly_payslips: BTreeMap<String, MonthlyPayslipInput>,
    pub grid_data: GridDataMap,
}

#[derive(Debug, Clone, Default)]
pub struct ImportedBackup {
    pub settings: Option<AppSettings>,
    pub salary_config: Option<SalaryConfig>,
    pub monthly_payslips: Option<BTreeMap<String, MonthlyPayslipInput>>,
    pub grid_data: GridDataMap,
}

pub fn build_backup_json(state: &AppState) -> String {
    let payload = BackupPayload {
        app: "cham_cong_doc".to_string(),
        version: 3,
        exported_at: now_iso_approx(),
        settings: state.settings.clone(),
        salary_config: state.salary_config.clone(),
        monthly_payslips: state.monthly_payslips.clone(),
        grid_data: state.grid_data.clone(),
    };
    serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
}

pub fn parse_backup_json(raw: &str) -> Option<ImportedBackup> {
    let val = serde_json::from_str::<serde_json::Value>(raw).ok()?;
    let grid_val = val.get("gridData")?;
    if !grid_val.is_object() {
        return None;
    }
    let grid_data = serde_json::from_value::<GridDataMap>(grid_val.clone()).ok()?;
    let settings = val
        .get("settings")
        .and_then(|v| serde_json::from_value::<AppSettings>(v.clone()).ok());
    let salary_config = val
        .get("salaryConfig")
        .and_then(|v| serde_json::from_value::<SalaryConfig>(v.clone()).ok());
    let monthly_payslips = val.get("monthlyPayslips").map(migrate_monthly_payslips_json);
    Some(ImportedBackup {
        settings,
        salary_config,
        monthly_payslips,
        grid_data,
    })
}

pub fn parse_grid_numeric(val: &str) -> f64 {
    if val.is_empty() || LeaveCode::from_str(val).is_some() {
        return 0.0;
    }
    if val == "✓" {
        return 1.0;
    }
    val.parse::<f64>().ok().filter(|n| n.is_finite()).unwrap_or(0.0)
}

fn round2(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

pub fn format_num_clean(n: f64) -> String {
    let r = round2(n);
    if (r - r.round()).abs() < 1e-6 {
        format!("{}", r.round() as i64)
    } else {
        let s = format!("{r:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn get_month_totals(grid_data: &GridDataMap, current_month: &str) -> MonthTotals {
    let (y, m) = parse_ym(current_month);
    let dim = days_in_month_gregorian(y, m);

    let mut day_work_days = 0.0;
    let mut night_work_days = 0.0;
    let mut day_ot_hours = 0.0;
    let mut night_ot_hours = 0.0;
    let mut day_sun_val = 0.0;
    let mut night_sun_val = 0.0;
    let mut day_holiday_val = 0.0;
    let mut night_holiday_val = 0.0;
    let mut leave_pn = 0u32;
    let mut leave_pl = 0u32;
    let mut leave_vr = 0u32;
    let mut leave_pb = 0u32;
    let mut leave_kp = 0u32;

    for day in 1..=dim {
        let key = format!("{y:04}-{m:02}-{day:02}");
        if let Some(c) = grid_data.get(&key) {
            let is_night = c.shift == Some(WorkShift::Night);
            match LeaveCode::from_str(&c.work) {
                Some(LeaveCode::PN) => leave_pn += 1,
                Some(LeaveCode::PL) => leave_pl += 1,
                Some(LeaveCode::VR) => leave_vr += 1,
                Some(LeaveCode::PB) => leave_pb += 1,
                Some(LeaveCode::KP) => leave_kp += 1,
                None => {
                    let w = parse_grid_numeric(&c.work);
                    if is_night {
                        night_work_days += w;
                    } else {
                        day_work_days += w;
                    }
                }
            }

            let ot_val = parse_grid_numeric(&c.ot);
            let sun_val = parse_grid_numeric(&c.sun);
            let hol_val = parse_grid_numeric(&c.holiday);

            if is_night {
                night_ot_hours += ot_val;
                night_sun_val += sun_val;
                night_holiday_val += hol_val;
            } else {
                day_ot_hours += ot_val;
                day_sun_val += sun_val;
                day_holiday_val += hol_val;
            }
        }
    }

    let r_day_work = round2(day_work_days);
    let r_night_work = round2(night_work_days);
    let r_day_ot = round2(day_ot_hours);
    let r_night_ot = round2(night_ot_hours);
    let r_day_sun = round2(day_sun_val);
    let r_night_sun = round2(night_sun_val);
    let r_day_hol = round2(day_holiday_val);
    let r_night_hol = round2(night_holiday_val);

    let sum_work = round2(r_day_work + r_night_work);
    let sum_ot = round2(r_day_ot + r_night_ot);
    let sum_sun = round2(r_day_sun + r_night_sun);
    let sum_holiday = round2(r_day_hol + r_night_hol);
    let paid_days = round2(sum_work + (leave_pn + leave_pl) as f64);
    let deduction_leave_days = leave_vr + leave_pb + leave_kp;

    MonthTotals {
        sum_work,
        sum_ot,
        sum_sun,
        sum_holiday,
        day_work_days: r_day_work,
        night_work_days: r_night_work,
        day_ot_hours: r_day_ot,
        night_ot_hours: r_night_ot,
        day_sun_val: r_day_sun,
        night_sun_val: r_night_sun,
        day_holiday_val: r_day_hol,
        night_holiday_val: r_night_hol,
        leave_pn,
        leave_pl,
        leave_vr,
        leave_pb,
        leave_kp,
        paid_days,
        deduction_leave_days,
    }
}

pub fn trigger_download(filename: &str, mime_type: &str, content: &str) -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Some(document) = window.document() else {
        return false;
    };
    let arr = js_sys::Array::new();
    arr.push(&wasm_bindgen::JsValue::from_str(content));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime_type);
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&arr, &opts) else {
        return false;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return false;
    };
    let Ok(el) = document.create_element("a") else {
        let _ = web_sys::Url::revoke_object_url(&url);
        return false;
    };
    let Ok(anchor) = el.dyn_into::<web_sys::HtmlAnchorElement>() else {
        let _ = web_sys::Url::revoke_object_url(&url);
        return false;
    };
    anchor.set_href(&url);
    anchor.set_download(filename);
    if let Some(body) = document.body() {
        let _ = body.append_child(&anchor);
        anchor.click();
        let _ = body.remove_child(&anchor);
    }
    let _ = web_sys::Url::revoke_object_url(&url);
    true
}

pub fn copy_to_clipboard(text: &str) -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let clipboard = window.navigator().clipboard();
    let _ = clipboard.write_text(text);
    true
}

pub fn encode_uri_component(s: &str) -> String {
    js_sys::encode_uri_component(s)
        .as_string()
        .unwrap_or_else(|| s.to_string())
}

pub fn trigger_print() {
    if let Some(window) = web_sys::window() {
        let _ = window.print();
    }
}

pub fn notification_permission_status() -> &'static str {
    let Some(window) = web_sys::window() else {
        return "unsupported";
    };
    if !js_sys::Reflect::has(&window, &wasm_bindgen::JsValue::from_str("Notification"))
        .unwrap_or(false)
    {
        return "unsupported";
    }
    match web_sys::Notification::permission() {
        web_sys::NotificationPermission::Granted => "granted",
        web_sys::NotificationPermission::Denied => "denied",
        _ => "default",
    }
}

pub fn request_notification_permission() {
    if notification_permission_status() == "default" {
        let _ = web_sys::Notification::request_permission();
    }
}

pub fn send_browser_notification(title: &str, body: &str) {
    let status = notification_permission_status();
    if status == "granted" {
        let opts = web_sys::NotificationOptions::new();
        opts.set_body(body);
        let _ = web_sys::Notification::new_with_options(title, &opts);
    } else if status == "default" {
        let _ = web_sys::Notification::request_permission();
    }
}
