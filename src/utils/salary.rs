use crate::types::{
    MonthTotals, MonthlyPayslipInput, OtRateKey, PayslipLineKey, RateInputMode, SalaryConfig,
};
use crate::utils::storage::format_num_clean;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayslipSection {
    Salary,
    Ot,
    Other,
    Deduction,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PayslipLineResult {
    pub key: PayslipLineKey,
    pub label: String,
    pub section: PayslipSection,
    pub auto_value: i64,
    pub final_value: i64,
    pub is_overridden: bool,
    pub hint: String,
    pub supports_hours: bool,
    pub percent: Option<u32>,
    pub auto_hours: f64,
    pub extra_hours: f64,
    pub work_days_tag: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PayslipCalculationResult {
    pub salary_lines: Vec<PayslipLineResult>,
    pub ot_lines: Vec<PayslipLineResult>,
    pub other_lines: Vec<PayslipLineResult>,
    pub deduction_lines: Vec<PayslipLineResult>,
    pub tong_luong: i64,
    pub tong_tang_ca: i64,
    pub tong_khoan_khac: i64,
    pub tong_thu_nhap: i64,
    pub tong_khau_tru: i64,
    pub thuc_lanh: i64,
    pub daily_base: f64,
    pub hourly_base: f64,
    pub work_ratio: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct OtRateTier {
    pub key: OtRateKey,
    pub label: &'static str,
    pub percent: u32,
}

pub const OT_RATE_TIERS: [OtRateTier; 8] = [
    OtRateTier {
        key: OtRateKey::Ot100,
        label: "Tăng ca 100%",
        percent: 100,
    },
    OtRateTier {
        key: OtRateKey::Ot150,
        label: "Tăng ca 150%",
        percent: 150,
    },
    OtRateTier {
        key: OtRateKey::Ot200,
        label: "Tăng ca 200%",
        percent: 200,
    },
    OtRateTier {
        key: OtRateKey::Ot210,
        label: "Tăng ca 210%",
        percent: 210,
    },
    OtRateTier {
        key: OtRateKey::Ot270,
        label: "Tăng ca 270%",
        percent: 270,
    },
    OtRateTier {
        key: OtRateKey::Ot300,
        label: "Tăng ca 300%",
        percent: 300,
    },
    OtRateTier {
        key: OtRateKey::Ot400,
        label: "Tăng ca 400%",
        percent: 400,
    },
    OtRateTier {
        key: OtRateKey::PhuCapCaDem30,
        label: "Phụ cấp ca đêm 30%",
        percent: 30,
    },
];

pub fn get_tier_percent(key: OtRateKey) -> u32 {
    OT_RATE_TIERS
        .iter()
        .find(|t| t.key == key)
        .map(|t| t.percent)
        .unwrap_or(150)
}

pub fn format_int_grouped(n: i64) -> String {
    let neg = n < 0;
    let abs = n.unsigned_abs().to_string();
    let mut out = String::with_capacity(abs.len() + abs.len() / 3 + 1);
    for (i, ch) in abs.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let grouped: String = out.chars().rev().collect();
    if neg {
        format!("-{grouped}")
    } else {
        grouped
    }
}

pub fn format_vnd(amount: i64) -> String {
    if amount == 0 {
        "-".to_string()
    } else {
        format_int_grouped(amount)
    }
}

pub fn format_vnd_full(amount: i64) -> String {
    format_int_grouped(amount)
}

pub fn format_vnd_f64(amount: f64) -> String {
    format_int_grouped(amount.round() as i64)
}

pub fn calculate_payslip(
    totals: &MonthTotals,
    config: &SalaryConfig,
    monthly_input: Option<&MonthlyPayslipInput>,
) -> PayslipCalculationResult {
    let std_days = if config.standard_work_days > 0.0 {
        config.standard_work_days
    } else {
        26.0
    };
    let hrs_per_day = if config.hours_per_day > 0.0 {
        config.hours_per_day
    } else {
        8.0
    };
    let work_ratio = if config.prorate_by_work_days {
        totals.paid_days / std_days
    } else {
        1.0
    };
    let daily_base = config.luong_cb / std_days;
    let hourly_base = config.luong_cb / std_days / hrs_per_day;

    let prorate_base = |monthly_amount: f64| -> f64 {
        if monthly_amount <= 0.0 {
            return 0.0;
        }
        if config.prorate_by_work_days && totals.paid_days <= 0.0 {
            return 0.0;
        }
        (monthly_amount * work_ratio).round()
    };

    let prorate_allowance = |monthly_amount: f64| -> f64 {
        if monthly_amount <= 0.0 {
            return 0.0;
        }
        if config.prorate_by_work_days && totals.paid_days <= 0.0 {
            return 0.0;
        }
        if config.prorate_by_work_days && config.prorate_allowances_by_work_days {
            (monthly_amount * work_ratio).round()
        } else {
            monthly_amount.round()
        }
    };

    let chuyen_can_auto = if config.chuyen_can <= 0.0
        || (config.prorate_by_work_days && totals.paid_days <= 0.0)
        || (config.deduct_attendance_on_leave && totals.deduction_leave_days > 0)
    {
        0.0
    } else {
        config.chuyen_can.round()
    };

    let day_ot_hours = totals.day_ot_hours;
    let night_ot_hours = totals.night_ot_hours;
    let day_sun_hours = if config.sunday_mode == RateInputMode::Days {
        totals.day_sun_val * hrs_per_day
    } else {
        totals.day_sun_val
    };
    let night_sun_hours = if config.sunday_mode == RateInputMode::Days {
        totals.night_sun_val * hrs_per_day
    } else {
        totals.night_sun_val
    };
    let day_holiday_hours = if config.holiday_mode == RateInputMode::Days {
        totals.day_holiday_val * hrs_per_day
    } else {
        totals.day_holiday_val
    };
    let night_holiday_hours = if config.holiday_mode == RateInputMode::Days {
        totals.night_holiday_val * hrs_per_day
    } else {
        totals.night_holiday_val
    };
    let night_base_allowance_hours = if config.enable_auto_night_allowance {
        totals.night_work_days * hrs_per_day
    } else {
        0.0
    };

    let get_auto_hours = |key: OtRateKey| -> f64 {
        let mut h = 0.0;
        if key == OtRateKey::PhuCapCaDem30 {
            h += night_base_allowance_hours;
        }
        if config.ot_target_key == key {
            h += day_ot_hours;
        }
        if config.sunday_target_key == key {
            h += day_sun_hours;
        }
        if config.holiday_target_key == key {
            h += day_holiday_hours;
        }
        if config.night_ot_target_key == key {
            h += night_ot_hours;
        }
        if config.night_sunday_target_key == key {
            h += night_sun_hours;
        }
        if config.night_holiday_target_key == key {
            h += night_holiday_hours;
        }
        (h * 100.0).round() / 100.0
    };

    let make_line = |key: PayslipLineKey,
                     label: &str,
                     section: PayslipSection,
                     auto_val: f64,
                     hint: String,
                     supports_hours: bool,
                     percent: Option<u32>,
                     auto_hours: f64,
                     extra_hours: f64,
                     work_days_tag: Option<String>|
     -> PayslipLineResult {
        let override_val = monthly_input
            .and_then(|m| m.overrides.get(&key).copied())
            .filter(|v| v.is_finite());
        let auto_rounded = auto_val.round() as i64;
        let final_val = override_val.map(|v| v.round() as i64).unwrap_or(auto_rounded);
        PayslipLineResult {
            key,
            label: label.to_string(),
            section,
            auto_value: auto_rounded,
            final_value: final_val,
            is_overridden: override_val.is_some(),
            hint,
            supports_hours,
            percent,
            auto_hours,
            extra_hours,
            work_days_tag,
        }
    };

    let allowance_ratio_text = if config.prorate_by_work_days && config.prorate_allowances_by_work_days {
        format!("{}/{} công", format_num_clean(totals.paid_days), format_num_clean(std_days))
    } else {
        "Cố định đủ tháng".to_string()
    };

    let work_days_tag = if totals.night_work_days > 0.0 {
        format!(
            "{} công ({} đêm)",
            format_num_clean(totals.paid_days),
            format_num_clean(totals.night_work_days)
        )
    } else {
        format!("{} công", format_num_clean(totals.paid_days))
    };

    let luong_cb_hint = if config.prorate_by_work_days {
        format!(
            "{} đ/ngày × {} công ({} ÷ {})",
            format_vnd_f64(daily_base),
            format_num_clean(totals.paid_days),
            format_vnd_f64(config.luong_cb),
            format_num_clean(std_days)
        )
    } else {
        format!("{} · Cố định đủ tháng", format_vnd_f64(config.luong_cb))
    };

    let cc_hint = if config.prorate_by_work_days && totals.paid_days <= 0.0 {
        "Chưa có công trong tháng".to_string()
    } else if config.deduct_attendance_on_leave && totals.deduction_leave_days > 0 {
        format!("Trừ chuyên cần ({} ngày nghỉ VR/PB/KP)", totals.deduction_leave_days)
    } else {
        "Đủ chuyên cần tháng".to_string()
    };

    let salary_lines = vec![
        make_line(
            PayslipLineKey::LuongCb,
            "Lương CB",
            PayslipSection::Salary,
            prorate_base(config.luong_cb),
            luong_cb_hint,
            false,
            None,
            0.0,
            0.0,
            Some(work_days_tag),
        ),
        make_line(
            PayslipLineKey::PhuCapKyNang,
            "Phụ cấp kỹ năng",
            PayslipSection::Salary,
            prorate_allowance(config.phu_cap_ky_nang),
            format!("{} × {}", format_vnd_f64(config.phu_cap_ky_nang), allowance_ratio_text),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::PhuCapCv,
            "Phụ cấp CV",
            PayslipSection::Salary,
            prorate_allowance(config.phu_cap_cv),
            format!("{} × {}", format_vnd_f64(config.phu_cap_cv), allowance_ratio_text),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::PhuCapTrachNhiem,
            "Phụ cấp Trách nhiệm",
            PayslipSection::Salary,
            prorate_allowance(config.phu_cap_trach_nhiem),
            format!(
                "{} × {}",
                format_vnd_f64(config.phu_cap_trach_nhiem),
                allowance_ratio_text
            ),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::HoTroDiLai,
            "Hỗ trợ đi lại",
            PayslipSection::Salary,
            prorate_allowance(config.ho_tro_di_lai),
            format!("{} × {}", format_vnd_f64(config.ho_tro_di_lai), allowance_ratio_text),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::HoTroNhaO,
            "Hỗ trợ Nhà ở",
            PayslipSection::Salary,
            prorate_allowance(config.ho_tro_nha_o),
            format!("{} × {}", format_vnd_f64(config.ho_tro_nha_o), allowance_ratio_text),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::ChuyenCan,
            "Chuyên cần",
            PayslipSection::Salary,
            chuyen_can_auto,
            cc_hint,
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::TroCapSinhHoat,
            "Trợ cấp sinh hoạt",
            PayslipSection::Salary,
            prorate_allowance(config.tro_cap_sinh_hoat),
            format!(
                "{} × {}",
                format_vnd_f64(config.tro_cap_sinh_hoat),
                allowance_ratio_text
            ),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::LienLac,
            "Liên Lạc",
            PayslipSection::Salary,
            prorate_allowance(config.lien_lac),
            format!("{} × {}", format_vnd_f64(config.lien_lac), allowance_ratio_text),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::ThamNien,
            "Thâm niên",
            PayslipSection::Salary,
            prorate_allowance(config.tham_nien),
            format!("{} × {}", format_vnd_f64(config.tham_nien), allowance_ratio_text),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::HieuSuat,
            "Hiệu suất",
            PayslipSection::Salary,
            prorate_allowance(config.hieu_suat),
            format!("{} × {}", format_vnd_f64(config.hieu_suat), allowance_ratio_text),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
    ];

    let ot_lines: Vec<PayslipLineResult> = OT_RATE_TIERS
        .iter()
        .map(|tier| {
            let auto_hrs = get_auto_hours(tier.key);
            let extra_hrs = monthly_input
                .and_then(|m| m.hours.get(&tier.key).copied())
                .filter(|v| v.is_finite())
                .unwrap_or(0.0);
            let total_hrs = auto_hrs + extra_hrs;
            let amount = total_hrs * hourly_base * (tier.percent as f64 / 100.0);
            make_line(
                tier.key.to_line_key(),
                tier.label,
                PayslipSection::Ot,
                amount,
                format!(
                    "{} giờ × {} × {}%",
                    format_num_clean(total_hrs),
                    format_vnd_f64(hourly_base),
                    tier.percent
                ),
                true,
                Some(tier.percent),
                auto_hrs,
                extra_hrs,
                None,
            )
        })
        .collect();

    let other_lines = vec![
        make_line(
            PayslipLineKey::TienCom,
            "Tiền cơm",
            PayslipSection::Other,
            totals.sum_work * config.meal_allowance_per_day,
            format!(
                "{} ngày đi làm × {}",
                format_num_clean(totals.sum_work),
                format_vnd_f64(config.meal_allowance_per_day)
            ),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::TienThuong,
            "Tiền thưởng",
            PayslipSection::Other,
            0.0,
            "Nhập thưởng tháng nếu có".to_string(),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::BuKhac,
            "Bù Khác",
            PayslipSection::Other,
            0.0,
            "Nhập khoản bù khác nếu có".to_string(),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::TienPhepNamConLai,
            "Tiền Phép năm còn lại",
            PayslipSection::Other,
            0.0,
            "Thanh toán phép năm tồn".to_string(),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::TroCapKinhNguyet,
            "Trợ cấp ngày kinh nguyệt công nhân nữ",
            PayslipSection::Other,
            0.0,
            "Nhập nếu được hưởng".to_string(),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
    ];

    let effective_insurance_base = if config.insurance_use_base_salary {
        config.luong_cb
    } else {
        config.insurance_base
    };
    let has_work_or_fixed = !config.prorate_by_work_days || totals.paid_days > 0.0;

    let bhxh_auto = if config.enable_insurance && has_work_or_fixed {
        (effective_insurance_base * 0.105).round()
    } else {
        0.0
    };
    let truy_bhyt_auto = if config.enable_truy_bhyt && has_work_or_fixed {
        (effective_insurance_base * 0.045).round()
    } else {
        0.0
    };
    let cong_doan_auto = if has_work_or_fixed { config.cong_doan } else { 0.0 };
    let thue_tncn_auto = if has_work_or_fixed {
        config.thue_tncn_default
    } else {
        0.0
    };
    let khau_tru_auto = if has_work_or_fixed {
        config.khau_tru_default
    } else {
        0.0
    };

    let deduction_lines = vec![
        make_line(
            PayslipLineKey::TruBhxh,
            "Trừ BHXH, YT, TN (10.5%)",
            PayslipSection::Deduction,
            bhxh_auto,
            if config.enable_insurance {
                format!("10.5% × {}", format_vnd_f64(effective_insurance_base))
            } else {
                "Đang tắt đóng BHXH".to_string()
            },
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::TruyBhyt,
            "Truy BHYT 4.5%",
            PayslipSection::Deduction,
            truy_bhyt_auto,
            if config.enable_truy_bhyt {
                format!("4.5% × {}", format_vnd_f64(effective_insurance_base))
            } else {
                "Đang tắt truy thu BHYT 4.5%".to_string()
            },
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::CongDoan,
            "Công Đoàn",
            PayslipSection::Deduction,
            cong_doan_auto,
            "Đoàn phí hàng tháng".to_string(),
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::ThueTncn,
            "Tổng Thuế TNCN",
            PayslipSection::Deduction,
            thue_tncn_auto,
            if thue_tncn_auto > 0.0 {
                "Theo mức cài đặt mặc định".to_string()
            } else {
                "Nhập thuế TNCN nếu phát sinh".to_string()
            },
            false,
            None,
            0.0,
            0.0,
            None,
        ),
        make_line(
            PayslipLineKey::KhauTru,
            "Khấu trừ",
            PayslipSection::Deduction,
            khau_tru_auto,
            if khau_tru_auto > 0.0 {
                "Theo mức cài đặt mặc định".to_string()
            } else {
                "Các khoản khấu trừ khác".to_string()
            },
            false,
            None,
            0.0,
            0.0,
            None,
        ),
    ];

    let tong_luong: i64 = salary_lines.iter().map(|l| l.final_value).sum();
    let tong_tang_ca: i64 = ot_lines.iter().map(|l| l.final_value).sum();
    let tong_khoan_khac: i64 = other_lines.iter().map(|l| l.final_value).sum();
    let tong_thu_nhap = tong_luong + tong_tang_ca + tong_khoan_khac;
    let tong_khau_tru: i64 = deduction_lines.iter().map(|l| l.final_value).sum();
    let thuc_lanh = tong_thu_nhap - tong_khau_tru;

    PayslipCalculationResult {
        salary_lines,
        ot_lines,
        other_lines,
        deduction_lines,
        tong_luong,
        tong_tang_ca,
        tong_khoan_khac,
        tong_thu_nhap,
        tong_khau_tru,
        thuc_lanh,
        daily_base,
        hourly_base,
        work_ratio,
    }
}
