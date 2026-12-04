const PI = Math.PI;

function INT(d: number): number {
  return Math.floor(d);
}

function jdFromDate(dd: number, mm: number, yy: number): number {
  const a = INT((14 - mm) / 12);
  const y = yy + 4800 - a;
  const m = mm + 12 * a - 3;
  let jd =
    dd +
    INT((153 * m + 2) / 5) +
    365 * y +
    INT(y / 4) -
    INT(y / 100) +
    INT(y / 400) -
    32045;
  if (jd < 2299161) {
    jd = dd + INT((153 * m + 2) / 5) + 365 * y + INT(y / 4) - 32083;
  }
  return jd;
}

function newMoon(k: number): number {
  const T = k / 1236.85;
  const T2 = T * T;
  const T3 = T2 * T;
  const dr = PI / 180;
  let Jd1 = 2415020.75933 + 29.53058868 * k + 0.0001178 * T2 - 0.000000155 * T3;
  Jd1 = Jd1 + 0.00033 * Math.sin((166.56 + 132.87 * T - 0.009173 * T2) * dr);
  const M = 359.2242 + 29.10535608 * k - 0.0000333 * T2 - 0.00000347 * T3;
  const Mpr = 306.0253 + 385.81691806 * k + 0.0107306 * T2 + 0.00001236 * T3;
  const F = 21.2964 + 390.67050646 * k - 0.0016528 * T2 - 0.00000239 * T3;
  let C1 = (0.1734 - 0.000393 * T) * Math.sin(M * dr) + 0.0021 * Math.sin(2 * dr * M);
  C1 = C1 - 0.4068 * Math.sin(Mpr * dr) + 0.0161 * Math.sin(dr * 2 * Mpr);
  C1 = C1 - 0.0004 * Math.sin(dr * 3 * Mpr);
  C1 = C1 + 0.0104 * Math.sin(dr * 2 * F) - 0.0051 * Math.sin(dr * (M + Mpr));
  C1 = C1 - 0.0074 * Math.sin(dr * (M - Mpr)) + 0.0004 * Math.sin(dr * (2 * F + M));
  C1 = C1 - 0.0004 * Math.sin(dr * (2 * F - M)) - 0.0006 * Math.sin(dr * (2 * F + Mpr));
  C1 = C1 + 0.001 * Math.sin(dr * (2 * F - Mpr)) + 0.0005 * Math.sin(dr * (2 * Mpr + M));
  const deltat =
    T < -11
      ? 0.001 + 0.000839 * T + 0.0002261 * T2 - 0.00000845 * T3 - 0.000000081 * T * T3
      : -0.000278 + 0.000265 * T + 0.000262 * T2;
  return Jd1 + C1 - deltat;
}

function sunLongitude(jdn: number): number {
  const T = (jdn - 2451545.0) / 36525;
  const T2 = T * T;
  const dr = PI / 180;
  const M = 357.5291 + 35999.0503 * T - 0.0001559 * T2 - 0.00000048 * T * T2;
  const L0 = 280.46645 + 36000.76983 * T + 0.0003032 * T2;
  let DL = (1.9146 - 0.004817 * T - 0.000014 * T2) * Math.sin(dr * M);
  DL = DL + (0.019993 - 0.000101 * T) * Math.sin(dr * 2 * M) + 0.00029 * Math.sin(dr * 3 * M);
  let L = (L0 + DL) * dr;
  L = L - PI * 2 * INT(L / (PI * 2));
  return L;
}

function getSunLongitude(dayNumber: number, timeZone: number): number {
  return INT((sunLongitude(dayNumber - 0.5 - timeZone / 24) / PI) * 6);
}

function getNewMoonDay(k: number, timeZone: number): number {
  return INT(newMoon(k) + 0.5 + timeZone / 24);
}

function getLunarMonth11(yy: number, timeZone: number): number {
  const off = jdFromDate(31, 12, yy) - 2415021;
  const k = INT(off / 29.530588853);
  let nm = getNewMoonDay(k, timeZone);
  const sunLong = getSunLongitude(nm, timeZone);
  if (sunLong >= 9) {
    nm = getNewMoonDay(k - 1, timeZone);
  }
  return nm;
}

function getLeapMonthOffset(a11: number, timeZone: number): number {
  const k = INT((a11 - 2415021.076998695) / 29.530588853 + 0.5);
  let last = 0;
  let i = 1;
  let arc = getSunLongitude(getNewMoonDay(k + i, timeZone), timeZone);
  do {
    last = arc;
    i++;
    arc = getSunLongitude(getNewMoonDay(k + i, timeZone), timeZone);
  } while (arc !== last && i < 14);
  return i - 1;
}

export interface LunarDate {
  day: number;
  month: number;
  year: number;
  leap: boolean;
}

export function convertSolar2Lunar(dd: number, mm: number, yy: number, timeZone = 7): LunarDate {
  const dayNumber = jdFromDate(dd, mm, yy);
  const k = INT((dayNumber - 2415021.076998695) / 29.530588853);
  let monthStart = getNewMoonDay(k + 1, timeZone);
  if (monthStart > dayNumber) {
    monthStart = getNewMoonDay(k, timeZone);
  }
  let a11 = getLunarMonth11(yy, timeZone);
  let b11 = a11;
  let lunarYear: number;
  if (a11 >= monthStart) {
    lunarYear = yy;
    a11 = getLunarMonth11(yy - 1, timeZone);
  } else {
    lunarYear = yy + 1;
    b11 = getLunarMonth11(yy + 1, timeZone);
  }
  const lunarDay = dayNumber - monthStart + 1;
  const diff = INT((monthStart - a11) / 29);
  let lunarLeap = false;
  let lunarMonth = diff + 11;
  if (b11 - a11 > 365) {
    const leapMonthDiff = getLeapMonthOffset(a11, timeZone);
    if (diff >= leapMonthDiff) {
      lunarMonth = diff + 10;
      if (diff === leapMonthDiff) {
        lunarLeap = true;
      }
    }
  }
  if (lunarMonth > 12) {
    lunarMonth = lunarMonth - 12;
  }
  if (lunarMonth >= 11 && diff < 4) {
    lunarYear -= 1;
  }
  return { day: lunarDay, month: lunarMonth, year: lunarYear, leap: lunarLeap };
}

function pad(n: number): string {
  return String(n).padStart(2, '0');
}

function toKey(dt: Date): string {
  return `${dt.getFullYear()}-${pad(dt.getMonth() + 1)}-${pad(dt.getDate())}`;
}

function getCoreHolidayName(year: number, month: number, day: number): string | null {
  // 1. Tết Dương lịch (1/1)
  if (month === 1 && day === 1) {
    return 'Tết Dương lịch (1/1)';
  }

  // 2. Ngày Giải phóng miền Nam (30/4) & Quốc tế Lao động (1/5)
  if (month === 4 && day === 30) {
    return 'Ngày Giải phóng miền Nam (30/4)';
  }
  if (month === 5 && day === 1) {
    return 'Ngày Quốc tế Lao động (1/5)';
  }

  // 3. Ngày Tổ quốc tri ân - Thương binh, Liệt sĩ (27/7, áp dụng từ năm 2027)
  if (year >= 2027 && month === 7 && day === 27) {
    return 'Ngày Tổ quốc tri ân (27/7)';
  }

  // 4. Lễ Quốc khánh (2 ngày: 2/9 và 1 ngày liền kề trước hoặc sau theo lịch từng năm)
  if (month === 9 && day === 2) {
    return 'Ngày Quốc khánh (2/9)';
  }
  if ((year === 2025 || year === 2026) && month === 9 && day === 1) {
    return 'Nghỉ lễ Quốc khánh (1/9)';
  }
  if (year !== 2025 && year !== 2026 && month === 9 && day === 3) {
    return 'Nghỉ lễ Quốc khánh (3/9)';
  }

  // 5. Ngày Văn hóa Việt Nam (24/11, áp dụng từ năm 2026)
  if (year >= 2026 && month === 11 && day === 24) {
    return 'Ngày Văn hóa Việt Nam (24/11)';
  }

  // 6. Các ngày lễ Âm lịch
  const lunar = convertSolar2Lunar(day, month, year, 7);

  // Giỗ Tổ Hùng Vương (10/3 Âm lịch)
  if (lunar.month === 3 && lunar.day === 10 && !lunar.leap) {
    return 'Giỗ Tổ Hùng Vương (10/3 ÂL)';
  }

  // Tết Nguyên Đán năm 2027 (chính thức từ 28 tháng Chạp đến hết Mùng 5 Tết, đã bao gồm nghỉ bù cuối tuần)
  if (year === 2027) {
    if (month === 2 && day === 4) return 'Tết Nguyên Đán (28 tháng Chạp)';
    if (month === 2 && day === 5) return 'Tết Nguyên Đán (29 tháng Chạp)';
    if (month === 2 && day === 6) return 'Tết Nguyên Đán (Mùng 1 Tết)';
    if (month === 2 && day === 7) return 'Tết Nguyên Đán (Mùng 2 Tết)';
    if (month === 2 && day === 8) return 'Tết Nguyên Đán (Mùng 3 Tết)';
    if (month === 2 && day === 9) return 'Nghỉ bù Tết Nguyên Đán (Mùng 4 Tết)';
    if (month === 2 && day === 10) return 'Nghỉ bù Tết Nguyên Đán (Mùng 5 Tết)';
  } else {
    // Tết Nguyên Đán mặc định: ngày cuối tháng Chạp + Mùng 1–4 Tết (5 ngày luật định)
    if (lunar.month === 1 && !lunar.leap && lunar.day >= 1 && lunar.day <= 4) {
      return `Tết Nguyên Đán (Mùng ${lunar.day} Tết)`;
    }

    const tomorrow = new Date(year, month - 1, day + 1);
    const nextLunar = convertSolar2Lunar(
      tomorrow.getDate(),
      tomorrow.getMonth() + 1,
      tomorrow.getFullYear(),
      7
    );
    if (nextLunar.month === 1 && nextLunar.day === 1 && !nextLunar.leap) {
      return `Tết Nguyên Đán (${lunar.day} tháng Chạp)`;
    }
  }

  return null;
}

const yearHolidayCache = new Map<number, Map<string, string>>();

function buildYearHolidayMap(year: number): Map<string, string> {
  const cached = yearHolidayCache.get(year);
  if (cached) return cached;

  const map = new Map<string, string>();
  const coreDates: { date: Date; name: string }[] = [];

  // Duyệt từ 25/12 năm trước đến 31/12 năm hiện tại để xử lý các ngày nghỉ bù giao năm nếu có
  const start = new Date(year, 0, 1);
  const end = new Date(year, 11, 31);

  for (let dt = new Date(start); dt <= end; dt.setDate(dt.getDate() + 1)) {
    const y = dt.getFullYear();
    const m = dt.getMonth() + 1;
    const d = dt.getDate();
    const name = getCoreHolidayName(y, m, d);
    if (name) {
      const copy = new Date(y, m - 1, d);
      map.set(toKey(copy), name);
      coreDates.push({ date: copy, name });
    }
  }

  // Khoản 3 Điều 111 BLLĐ: Ngày lễ trùng Chủ nhật (ngày nghỉ hằng tuần) được nghỉ bù ngày làm việc kế tiếp
  // (Năm 2027 lịch Tết đã bao gồm sẵn 2 ngày nghỉ bù Mùng 4 & Mùng 5 Tết)
  for (const item of coreDates) {
    if (year === 2027 && item.name.includes('Tết Nguyên Đán')) continue;
    if (item.date.getDay() === 0) {
      const comp = new Date(item.date);
      comp.setDate(comp.getDate() + 1);
      while (comp.getDay() === 0 || map.has(toKey(comp))) {
        comp.setDate(comp.getDate() + 1);
      }
      if (comp.getFullYear() === year) {
        map.set(toKey(comp), `Nghỉ bù ${item.name}`);
      }
    }
  }

  yearHolidayCache.set(year, map);
  return map;
}

export interface VietnameseHolidayItem {
  dateKey: string;
  day: number;
  month: number;
  year: number;
  weekday: string;
  name: string;
  isCompensatory: boolean;
}

const WEEKDAY_NAMES = ['CN', 'T2', 'T3', 'T4', 'T5', 'T6', 'T7'];

/**
 * Trả về tên ngày Lễ Việt Nam được nghỉ hưởng lương (bao gồm cả ngày nghỉ bù khi trùng Chủ nhật),
 * hoặc null nếu là ngày làm việc bình thường.
 */
export function getVietnameseHolidayName(year: number, month: number, day: number): string | null {
  const map = buildYearHolidayMap(year);
  const key = `${year}-${pad(month)}-${pad(day)}`;
  return map.get(key) ?? null;
}

/**
 * Liệt kê đầy đủ các ngày lễ Việt Nam được nghỉ hưởng lương trong một năm dương lịch.
 */
export function getVietnameseHolidaysForYear(year: number): VietnameseHolidayItem[] {
  const map = buildYearHolidayMap(year);
  const items: VietnameseHolidayItem[] = [];
  for (const [dateKey, name] of map.entries()) {
    const [yy, mm, dd] = dateKey.split('-').map(Number);
    const wd = WEEKDAY_NAMES[new Date(yy, mm - 1, dd).getDay()];
    items.push({
      dateKey,
      day: dd,
      month: mm,
      year: yy,
      weekday: wd,
      name,
      isCompensatory: name.startsWith('Nghỉ bù'),
    });
  }
  items.sort((a, b) => a.dateKey.localeCompare(b.dateKey));
  return items;
}
