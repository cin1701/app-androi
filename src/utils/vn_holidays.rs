use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LunarDate {
    pub day: i32,
    pub month: i32,
    pub year: i32,
    pub leap: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VietnameseHolidayItem {
    pub date_key: String,
    pub day: u32,
    pub month: u32,
    pub year: i32,
    pub weekday: &'static str,
    pub name: String,
    pub is_compensatory: bool,
}

const WEEKDAY_NAMES: [&str; 7] = ["CN", "T2", "T3", "T4", "T5", "T6", "T7"];

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

pub fn days_in_month_gregorian(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Returns 0 = Sunday, 1 = Monday, ..., 6 = Saturday
pub fn weekday_of(year: i32, month: u32, day: u32) -> usize {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = year;
    let m = month as i32;
    let d = day as i32;
    if m < 3 {
        y -= 1;
    }
    let idx = (y + y / 4 - y / 100 + y / 400 + T[(m - 1) as usize] + d).rem_euclid(7);
    idx as usize
}

fn next_day(year: i32, month: u32, day: u32) -> (i32, u32, u32) {
    let dim = days_in_month_gregorian(year, month);
    if day < dim {
        (year, month, day + 1)
    } else if month < 12 {
        (year, month + 1, 1)
    } else {
        (year + 1, 1, 1)
    }
}

fn jd_from_date(dd: i32, mm: i32, yy: i32) -> i32 {
    let a = (14 - mm).div_euclid(12);
    let y = yy + 4800 - a;
    let m = mm + 12 * a - 3;
    let mut jd = dd
        + (153 * m + 2).div_euclid(5)
        + 365 * y
        + y.div_euclid(4)
        - y.div_euclid(100)
        + y.div_euclid(400)
        - 32045;
    if jd < 2299161 {
        jd = dd + (153 * m + 2).div_euclid(5) + 365 * y + y.div_euclid(4) - 32083;
    }
    jd
}

fn new_moon(k: i32) -> f64 {
    let kf = k as f64;
    let t = kf / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let dr = PI / 180.0;
    let mut jd1 = 2415020.75933 + 29.53058868 * kf + 0.0001178 * t2 - 0.000000155 * t3;
    jd1 += 0.00033 * ((166.56 + 132.87 * t - 0.009173 * t2) * dr).sin();
    let m = 359.2242 + 29.10535608 * kf - 0.0000333 * t2 - 0.00000347 * t3;
    let mpr = 306.0253 + 385.81691806 * kf + 0.0107306 * t2 + 0.00001236 * t3;
    let f = 21.2964 + 390.67050646 * kf - 0.0016528 * t2 - 0.00000239 * t3;
    let mut c1 = (0.1734 - 0.000393 * t) * (m * dr).sin() + 0.0021 * (2.0 * dr * m).sin();
    c1 = c1 - 0.4068 * (mpr * dr).sin() + 0.0161 * (dr * 2.0 * mpr).sin();
    c1 -= 0.0004 * (dr * 3.0 * mpr).sin();
    c1 = c1 + 0.0104 * (dr * 2.0 * f).sin() - 0.0051 * (dr * (m + mpr)).sin();
    c1 = c1 - 0.0074 * (dr * (m - mpr)).sin() + 0.0004 * (dr * (2.0 * f + m)).sin();
    c1 = c1 - 0.0004 * (dr * (2.0 * f - m)).sin() - 0.0006 * (dr * (2.0 * f + mpr)).sin();
    c1 = c1 + 0.001 * (dr * (2.0 * f - mpr)).sin() + 0.0005 * (dr * (2.0 * mpr + m)).sin();
    let deltat = if t < -11.0 {
        0.001 + 0.000839 * t + 0.0002261 * t2 - 0.00000845 * t3 - 0.000000081 * t * t3
    } else {
        -0.000278 + 0.000265 * t + 0.000262 * t2
    };
    jd1 + c1 - deltat
}

fn sun_longitude(jdn: f64) -> f64 {
    let t = (jdn - 2451545.0) / 36525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.5291 + 35999.0503 * t - 0.0001559 * t2 - 0.00000048 * t * t2;
    let l0 = 280.46645 + 36000.76983 * t + 0.0003032 * t2;
    let mut dl = (1.9146 - 0.004817 * t - 0.000014 * t2) * (dr * m).sin();
    dl = dl + (0.019993 - 0.000101 * t) * (dr * 2.0 * m).sin() + 0.00029 * (dr * 3.0 * m).sin();
    let mut l = (l0 + dl) * dr;
    l -= PI * 2.0 * (l / (PI * 2.0)).floor();
    l
}

fn get_sun_longitude(day_number: i32, time_zone: i32) -> i32 {
    let v = (sun_longitude(day_number as f64 - 0.5 - (time_zone as f64) / 24.0) / PI) * 6.0;
    v.floor() as i32
}

fn get_new_moon_day(k: i32, time_zone: i32) -> i32 {
    (new_moon(k) + 0.5 + (time_zone as f64) / 24.0).floor() as i32
}

fn get_lunar_month_11(yy: i32, time_zone: i32) -> i32 {
    let off = (jd_from_date(31, 12, yy) - 2415021) as f64;
    let k = (off / 29.530588853).floor() as i32;
    let mut nm = get_new_moon_day(k, time_zone);
    let sun_long = get_sun_longitude(nm, time_zone);
    if sun_long >= 9 {
        nm = get_new_moon_day(k - 1, time_zone);
    }
    nm
}

fn get_leap_month_offset(a11: i32, time_zone: i32) -> i32 {
    let k = ((a11 as f64 - 2415021.076998695) / 29.530588853 + 0.5).floor() as i32;
    let mut i = 1;
    let mut arc = get_sun_longitude(get_new_moon_day(k + i, time_zone), time_zone);
    loop {
        let last = arc;
        i += 1;
        arc = get_sun_longitude(get_new_moon_day(k + i, time_zone), time_zone);
        if arc == last || i >= 14 {
            break;
        }
    }
    i - 1
}

pub fn convert_solar_to_lunar(dd: i32, mm: i32, yy: i32, time_zone: i32) -> LunarDate {
    let day_number = jd_from_date(dd, mm, yy);
    let k = ((day_number as f64 - 2415021.076998695) / 29.530588853).floor() as i32;
    let mut month_start = get_new_moon_day(k + 1, time_zone);
    if month_start > day_number {
        month_start = get_new_moon_day(k, time_zone);
    }
    let mut a11 = get_lunar_month_11(yy, time_zone);
    let mut b11 = a11;
    let mut lunar_year = if a11 >= month_start {
        a11 = get_lunar_month_11(yy - 1, time_zone);
        yy
    } else {
        b11 = get_lunar_month_11(yy + 1, time_zone);
        yy + 1
    };
    let lunar_day = day_number - month_start + 1;
    let diff = (month_start - a11).div_euclid(29);
    let mut lunar_leap = false;
    let mut lunar_month = diff + 11;
    if b11 - a11 > 365 {
        let leap_month_diff = get_leap_month_offset(a11, time_zone);
        if diff >= leap_month_diff {
            lunar_month = diff + 10;
            if diff == leap_month_diff {
                lunar_leap = true;
            }
        }
    }
    if lunar_month > 12 {
        lunar_month -= 12;
    }
    if lunar_month >= 11 && diff < 4 {
        lunar_year -= 1;
    }
    LunarDate {
        day: lunar_day,
        month: lunar_month,
        year: lunar_year,
        leap: lunar_leap,
    }
}

fn date_key(year: i32, month: u32, day: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

fn get_core_holiday_name(year: i32, month: u32, day: u32) -> Option<String> {
    if month == 1 && day == 1 {
        return Some("Tết Dương lịch (1/1)".to_string());
    }
    if month == 4 && day == 30 {
        return Some("Ngày Giải phóng miền Nam (30/4)".to_string());
    }
    if month == 5 && day == 1 {
        return Some("Ngày Quốc tế Lao động (1/5)".to_string());
    }
    if year >= 2027 && month == 7 && day == 27 {
        return Some("Ngày Tổ quốc tri ân (27/7)".to_string());
    }
    if month == 9 && day == 2 {
        return Some("Ngày Quốc khánh (2/9)".to_string());
    }
    if (year == 2025 || year == 2026) && month == 9 && day == 1 {
        return Some("Nghỉ lễ Quốc khánh (1/9)".to_string());
    }
    if year != 2025 && year != 2026 && month == 9 && day == 3 {
        return Some("Nghỉ lễ Quốc khánh (3/9)".to_string());
    }
    if year >= 2026 && month == 11 && day == 24 {
        return Some("Ngày Văn hóa Việt Nam (24/11)".to_string());
    }

    let lunar = convert_solar_to_lunar(day as i32, month as i32, year, 7);
    if lunar.month == 3 && lunar.day == 10 && !lunar.leap {
        return Some("Giỗ Tổ Hùng Vương (10/3 ÂL)".to_string());
    }

    if year == 2027 {
        if month == 2 && day == 4 {
            return Some("Tết Nguyên Đán (28 tháng Chạp)".to_string());
        }
        if month == 2 && day == 5 {
            return Some("Tết Nguyên Đán (29 tháng Chạp)".to_string());
        }
        if month == 2 && day == 6 {
            return Some("Tết Nguyên Đán (Mùng 1 Tết)".to_string());
        }
        if month == 2 && day == 7 {
            return Some("Tết Nguyên Đán (Mùng 2 Tết)".to_string());
        }
        if month == 2 && day == 8 {
            return Some("Tết Nguyên Đán (Mùng 3 Tết)".to_string());
        }
        if month == 2 && day == 9 {
            return Some("Nghỉ bù Tết Nguyên Đán (Mùng 4 Tết)".to_string());
        }
        if month == 2 && day == 10 {
            return Some("Nghỉ bù Tết Nguyên Đán (Mùng 5 Tết)".to_string());
        }
    } else {
        if lunar.month == 1 && !lunar.leap && (1..=4).contains(&lunar.day) {
            return Some(format!("Tết Nguyên Đán (Mùng {} Tết)", lunar.day));
        }
        let (ny, nm, nd) = next_day(year, month, day);
        let next_lunar = convert_solar_to_lunar(nd as i32, nm as i32, ny, 7);
        if next_lunar.month == 1 && next_lunar.day == 1 && !next_lunar.leap {
            return Some(format!("Tết Nguyên Đán ({} tháng Chạp)", lunar.day));
        }
    }

    None
}

thread_local! {
    static YEAR_HOLIDAY_CACHE: RefCell<HashMap<i32, HashMap<String, String>>> = RefCell::new(HashMap::new());
}

fn build_year_holiday_map(year: i32) -> HashMap<String, String> {
    YEAR_HOLIDAY_CACHE.with(|cache| {
        if let Some(existing) = cache.borrow().get(&year) {
            return existing.clone();
        }

        let mut map = HashMap::new();
        let mut core_dates: Vec<(i32, u32, u32, String)> = Vec::new();

        for month in 1..=12 {
            let dim = days_in_month_gregorian(year, month);
            for day in 1..=dim {
                if let Some(name) = get_core_holiday_name(year, month, day) {
                    map.insert(date_key(year, month, day), name.clone());
                    core_dates.push((year, month, day, name));
                }
            }
        }

        for (y, m, d, name) in core_dates {
            if year == 2027 && name.contains("Tết Nguyên Đán") {
                continue;
            }
            if weekday_of(y, m, d) == 0 {
                let (mut cy, mut cm, mut cd) = next_day(y, m, d);
                while weekday_of(cy, cm, cd) == 0 || map.contains_key(&date_key(cy, cm, cd)) {
                    (cy, cm, cd) = next_day(cy, cm, cd);
                }
                if cy == year {
                    map.insert(date_key(cy, cm, cd), format!("Nghỉ bù {name}"));
                }
            }
        }

        cache.borrow_mut().insert(year, map.clone());
        map
    })
}

pub fn get_vietnamese_holiday_name(year: i32, month: u32, day: u32) -> Option<String> {
    let map = build_year_holiday_map(year);
    map.get(&date_key(year, month, day)).cloned()
}

pub fn get_vietnamese_holidays_for_year(year: i32) -> Vec<VietnameseHolidayItem> {
    let map = build_year_holiday_map(year);
    let mut items: Vec<VietnameseHolidayItem> = map
        .into_iter()
        .filter_map(|(dk, name)| {
            let parts: Vec<&str> = dk.split('-').collect();
            if parts.len() != 3 {
                return None;
            }
            let yy = parts[0].parse::<i32>().ok()?;
            let mm = parts[1].parse::<u32>().ok()?;
            let dd = parts[2].parse::<u32>().ok()?;
            let wd = WEEKDAY_NAMES[weekday_of(yy, mm, dd)];
            let is_comp = name.starts_with("Nghỉ bù");
            Some(VietnameseHolidayItem {
                date_key: dk,
                day: dd,
                month: mm,
                year: yy,
                weekday: wd,
                name,
                is_compensatory: is_comp,
            })
        })
        .collect();
    items.sort_by(|a, b| a.date_key.cmp(&b.date_key));
    items
}
