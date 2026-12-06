use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LeaveCode {
    PN,
    PL,
    VR,
    PB,
    KP,
}

impl LeaveCode {
    #[allow(dead_code)]
    pub const ALL: [LeaveCode; 5] = [
        LeaveCode::PN,
        LeaveCode::PL,
        LeaveCode::VR,
        LeaveCode::PB,
        LeaveCode::KP,
    ];

    #[allow(dead_code)]
    pub fn as_str(&self) -> &'static str {
        match self {
            LeaveCode::PN => "PN",
            LeaveCode::PL => "PL",
            LeaveCode::VR => "VR",
            LeaveCode::PB => "PB",
            LeaveCode::KP => "KP",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "PN" => Some(LeaveCode::PN),
            "PL" => Some(LeaveCode::PL),
            "VR" => Some(LeaveCode::VR),
            "PB" => Some(LeaveCode::PB),
            "KP" => Some(LeaveCode::KP),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TabId {
    #[default]
    Grid,
    Salary,
    Stats,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum OtRateKey {
    #[serde(rename = "phuCapCaDem30")]
    PhuCapCaDem30,
    #[serde(rename = "ot100")]
    Ot100,
    #[serde(rename = "ot150")]
    Ot150,
    #[serde(rename = "ot200")]
    Ot200,
    #[serde(rename = "ot210")]
    Ot210,
    #[serde(rename = "ot270")]
    Ot270,
    #[serde(rename = "ot300")]
    Ot300,
    #[serde(rename = "ot400")]
    Ot400,
}

impl OtRateKey {
    #[allow(dead_code)]
    pub fn as_str(&self) -> &'static str {
        match self {
            OtRateKey::PhuCapCaDem30 => "phuCapCaDem30",
            OtRateKey::Ot100 => "ot100",
            OtRateKey::Ot150 => "ot150",
            OtRateKey::Ot200 => "ot200",
            OtRateKey::Ot210 => "ot210",
            OtRateKey::Ot270 => "ot270",
            OtRateKey::Ot300 => "ot300",
            OtRateKey::Ot400 => "ot400",
        }
    }

    pub fn from_str_migrated(s: &str) -> Option<Self> {
        match s {
            "phuCapCaDem30" => Some(OtRateKey::PhuCapCaDem30),
            "ot100" => Some(OtRateKey::Ot100),
            "ot150" | "ot15" | "ot17" => Some(OtRateKey::Ot150),
            "ot200" => Some(OtRateKey::Ot200),
            "ot210" | "ot21" => Some(OtRateKey::Ot210),
            "ot270" | "ot27" => Some(OtRateKey::Ot270),
            "ot300" | "ot30" => Some(OtRateKey::Ot300),
            "ot400" | "ot39" => Some(OtRateKey::Ot400),
            _ => None,
        }
    }

    pub fn to_line_key(self) -> PayslipLineKey {
        match self {
            OtRateKey::PhuCapCaDem30 => PayslipLineKey::PhuCapCaDem30,
            OtRateKey::Ot100 => PayslipLineKey::Ot100,
            OtRateKey::Ot150 => PayslipLineKey::Ot150,
            OtRateKey::Ot200 => PayslipLineKey::Ot200,
            OtRateKey::Ot210 => PayslipLineKey::Ot210,
            OtRateKey::Ot270 => PayslipLineKey::Ot270,
            OtRateKey::Ot300 => PayslipLineKey::Ot300,
            OtRateKey::Ot400 => PayslipLineKey::Ot400,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WorkShift {
    #[default]
    Day,
    Night,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GridDayCell {
    pub work: String,
    pub ot: String,
    pub sun: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub holiday: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<WorkShift>,
}

pub type GridDataMap = BTreeMap<String, GridDayCell>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReminderDays {
    #[default]
    Workdays,
    Everyday,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub annual_leave_total: u32,
    pub gmail_email: String,
    pub last_gmail_backup: String,
    pub reminder_enabled: bool,
    pub reminder_time: String,
    pub reminder_days: ReminderDays,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            annual_leave_total: 12,
            gmail_email: String::new(),
            last_gmail_backup: String::new(),
            reminder_enabled: false,
            reminder_time: "17:30".to_string(),
            reminder_days: ReminderDays::Workdays,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RateInputMode {
    #[default]
    Hours,
    Days,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SalaryConfig {
    pub standard_work_days: f64,
    pub hours_per_day: f64,
    pub prorate_by_work_days: bool,
    pub prorate_allowances_by_work_days: bool,
    pub deduct_attendance_on_leave: bool,
    pub ot_target_key: OtRateKey,
    pub sunday_mode: RateInputMode,
    pub sunday_target_key: OtRateKey,
    pub holiday_mode: RateInputMode,
    pub holiday_target_key: OtRateKey,
    pub enable_auto_night_allowance: bool,
    pub night_ot_target_key: OtRateKey,
    pub night_sunday_target_key: OtRateKey,
    pub night_holiday_target_key: OtRateKey,
    pub luong_cb: f64,
    pub phu_cap_ky_nang: f64,
    pub phu_cap_cv: f64,
    pub phu_cap_trach_nhiem: f64,
    pub ho_tro_di_lai: f64,
    pub ho_tro_nha_o: f64,
    pub chuyen_can: f64,
    pub tro_cap_sinh_hoat: f64,
    pub lien_lac: f64,
    pub tham_nien: f64,
    pub hieu_suat: f64,
    pub meal_allowance_per_day: f64,
    pub enable_insurance: bool,
    pub insurance_use_base_salary: bool,
    pub insurance_base: f64,
    pub enable_truy_bhyt: bool,
    pub cong_doan: f64,
    pub thue_tncn_default: f64,
    pub khau_tru_default: f64,
}

impl Default for SalaryConfig {
    fn default() -> Self {
        Self {
            standard_work_days: 26.0,
            hours_per_day: 8.0,
            prorate_by_work_days: true,
            prorate_allowances_by_work_days: true,
            deduct_attendance_on_leave: true,
            ot_target_key: OtRateKey::Ot150,
            sunday_mode: RateInputMode::Hours,
            sunday_target_key: OtRateKey::Ot200,
            holiday_mode: RateInputMode::Hours,
            holiday_target_key: OtRateKey::Ot300,
            enable_auto_night_allowance: true,
            night_ot_target_key: OtRateKey::Ot210,
            night_sunday_target_key: OtRateKey::Ot270,
            night_holiday_target_key: OtRateKey::Ot400,
            luong_cb: 5_800_000.0,
            phu_cap_ky_nang: 0.0,
            phu_cap_cv: 0.0,
            phu_cap_trach_nhiem: 0.0,
            ho_tro_di_lai: 500_000.0,
            ho_tro_nha_o: 500_000.0,
            chuyen_can: 250_000.0,
            tro_cap_sinh_hoat: 0.0,
            lien_lac: 0.0,
            tham_nien: 0.0,
            hieu_suat: 1_200_000.0,
            meal_allowance_per_day: 30_000.0,
            enable_insurance: true,
            insurance_use_base_salary: true,
            insurance_base: 5_800_000.0,
            enable_truy_bhyt: false,
            cong_doan: 40_000.0,
            thue_tncn_default: 0.0,
            khau_tru_default: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PayslipLineKey {
    #[serde(rename = "luongCb")]
    LuongCb,
    #[serde(rename = "phuCapKyNang")]
    PhuCapKyNang,
    #[serde(rename = "phuCapCv")]
    PhuCapCv,
    #[serde(rename = "phuCapTrachNhiem")]
    PhuCapTrachNhiem,
    #[serde(rename = "hoTroDiLai")]
    HoTroDiLai,
    #[serde(rename = "hoTroNhaO")]
    HoTroNhaO,
    #[serde(rename = "chuyenCan")]
    ChuyenCan,
    #[serde(rename = "troCapSinhHoat")]
    TroCapSinhHoat,
    #[serde(rename = "lienLac")]
    LienLac,
    #[serde(rename = "thamNien")]
    ThamNien,
    #[serde(rename = "hieuSuat")]
    HieuSuat,
    #[serde(rename = "phuCapCaDem30")]
    PhuCapCaDem30,
    #[serde(rename = "ot100")]
    Ot100,
    #[serde(rename = "ot150")]
    Ot150,
    #[serde(rename = "ot200")]
    Ot200,
    #[serde(rename = "ot210")]
    Ot210,
    #[serde(rename = "ot270")]
    Ot270,
    #[serde(rename = "ot300")]
    Ot300,
    #[serde(rename = "ot400")]
    Ot400,
    #[serde(rename = "tienCom")]
    TienCom,
    #[serde(rename = "tienThuong")]
    TienThuong,
    #[serde(rename = "buKhac")]
    BuKhac,
    #[serde(rename = "tienPhepNamConLai")]
    TienPhepNamConLai,
    #[serde(rename = "troCapKinhNguyet")]
    TroCapKinhNguyet,
    #[serde(rename = "truBhxh")]
    TruBhxh,
    #[serde(rename = "truyBhyt")]
    TruyBhyt,
    #[serde(rename = "congDoan")]
    CongDoan,
    #[serde(rename = "thueTncn")]
    ThueTncn,
    #[serde(rename = "khauTru")]
    KhauTru,
}

impl PayslipLineKey {
    pub fn as_ot_key(self) -> Option<OtRateKey> {
        match self {
            PayslipLineKey::PhuCapCaDem30 => Some(OtRateKey::PhuCapCaDem30),
            PayslipLineKey::Ot100 => Some(OtRateKey::Ot100),
            PayslipLineKey::Ot150 => Some(OtRateKey::Ot150),
            PayslipLineKey::Ot200 => Some(OtRateKey::Ot200),
            PayslipLineKey::Ot210 => Some(OtRateKey::Ot210),
            PayslipLineKey::Ot270 => Some(OtRateKey::Ot270),
            PayslipLineKey::Ot300 => Some(OtRateKey::Ot300),
            PayslipLineKey::Ot400 => Some(OtRateKey::Ot400),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MonthlyPayslipInput {
    pub overrides: BTreeMap<PayslipLineKey, f64>,
    pub hours: BTreeMap<OtRateKey, f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppState {
    pub settings: AppSettings,
    pub salary_config: SalaryConfig,
    pub monthly_payslips: BTreeMap<String, MonthlyPayslipInput>,
    pub current_month: String,
    pub active_tab: TabId,
    pub grid_data: GridDataMap,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            settings: AppSettings::default(),
            salary_config: SalaryConfig::default(),
            monthly_payslips: BTreeMap::new(),
            current_month: String::new(),
            active_tab: TabId::Grid,
            grid_data: GridDataMap::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MonthTotals {
    pub sum_work: f64,
    pub sum_ot: f64,
    pub sum_sun: f64,
    pub sum_holiday: f64,
    pub day_work_days: f64,
    pub night_work_days: f64,
    pub day_ot_hours: f64,
    pub night_ot_hours: f64,
    pub day_sun_val: f64,
    pub night_sun_val: f64,
    pub day_holiday_val: f64,
    pub night_holiday_val: f64,
    pub leave_pn: u32,
    pub leave_pl: u32,
    pub leave_vr: u32,
    pub leave_pb: u32,
    pub leave_kp: u32,
    pub paid_days: f64,
    pub deduction_leave_days: u32,
}
