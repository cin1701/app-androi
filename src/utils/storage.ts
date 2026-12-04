import {
  AppState,
  GridDataMap,
  LeaveCode,
  LEAVE_CODES,
  MonthTotals,
  MonthlyPayslipInput,
  OtRateKey,
  PayslipLineKey,
  SalaryConfig,
} from '../types';

export const STORAGE_KEY = 'cham_cong_doc_v2';

export function pad2(n: number): string {
  return String(n).padStart(2, '0');
}

export function todayStr(): string {
  const d = new Date();
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}

export function monthStrFromDate(dateStr: string): string {
  return dateStr.slice(0, 7);
}

export function offsetDateStr(daysOffset: number): string {
  const d = new Date();
  d.setDate(d.getDate() + daysOffset);
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}

export function formatViDate(dateStr: string): string {
  const [y, m, d] = dateStr.split('-').map(Number);
  const dt = new Date(y, m - 1, d);
  const days = ['Chủ Nhật', 'Thứ Hai', 'Thứ Ba', 'Thứ Tư', 'Thứ Năm', 'Thứ Sáu', 'Thứ Bảy'];
  return `${days[dt.getDay()]}, ${pad2(d)}/${pad2(m)}/${y}`;
}

export function createSampleGridData(): GridDataMap {
  const d1 = offsetDateStr(-3);
  const d2 = offsetDateStr(-2);
  const d3 = offsetDateStr(-1);
  return {
    [d1]: { work: '1', ot: '', sun: '', holiday: '' },
    [d2]: { work: '1', ot: '2', sun: '', holiday: '' },
    [d3]: { work: '0.5', ot: '', sun: '', holiday: '' },
  };
}

export const defaultSalaryConfig: SalaryConfig = {
  standardWorkDays: 26,
  hoursPerDay: 8,
  prorateByWorkDays: true,
  prorateAllowancesByWorkDays: true,
  deductAttendanceOnLeave: true,
  otTargetKey: 'ot150',
  sundayMode: 'hours',
  sundayTargetKey: 'ot200',
  holidayMode: 'hours',
  holidayTargetKey: 'ot300',
  enableAutoNightAllowance: true,
  nightOtTargetKey: 'ot210',
  nightSundayTargetKey: 'ot270',
  nightHolidayTargetKey: 'ot400',
  luongCb: 5_800_000,
  phuCapKyNang: 0,
  phuCapCv: 0,
  phuCapTrachNhiem: 0,
  hoTroDiLai: 500_000,
  hoTroNhaO: 500_000,
  chuyenCan: 250_000,
  troCapSinhHoat: 0,
  lienLac: 0,
  thamNien: 0,
  hieuSuat: 1_200_000,
  mealAllowancePerDay: 30_000,
  enableInsurance: true,
  insuranceUseBaseSalary: true,
  insuranceBase: 5_800_000,
  enableTruyBhyt: false,
  congDoan: 40_000,
  thueTncnDefault: 0,
  khauTruDefault: 0,
};

const OLD_OT_KEY_MAP: Record<string, OtRateKey> = {
  ot15: 'ot150',
  ot17: 'ot150',
  ot21: 'ot210',
  ot27: 'ot270',
  ot30: 'ot300',
  ot39: 'ot400',
};

const VALID_OT_KEYS: OtRateKey[] = [
  'phuCapCaDem30',
  'ot100',
  'ot150',
  'ot200',
  'ot210',
  'ot270',
  'ot300',
  'ot400',
];

function migrateOtKey(key: unknown, fallback: OtRateKey): OtRateKey {
  if (typeof key !== 'string') return fallback;
  if (VALID_OT_KEYS.includes(key as OtRateKey)) return key as OtRateKey;
  return OLD_OT_KEY_MAP[key] || fallback;
}

function migrateMonthlyPayslips(
  raw: unknown
): Record<string, MonthlyPayslipInput> {
  if (!raw || typeof raw !== 'object') return {};
  const result: Record<string, MonthlyPayslipInput> = {};
  for (const [month, val] of Object.entries(raw as Record<string, unknown>)) {
    if (!val || typeof val !== 'object') continue;
    const entry = val as { overrides?: Record<string, number>; hours?: Record<string, number> };
    const nextOverrides: Partial<Record<PayslipLineKey, number>> = {};
    const nextHours: Partial<Record<OtRateKey, number>> = {};

    if (entry.overrides && typeof entry.overrides === 'object') {
      for (const [k, v] of Object.entries(entry.overrides)) {
        if (typeof v !== 'number') continue;
        const mapped = (OLD_OT_KEY_MAP[k] || k) as PayslipLineKey;
        nextOverrides[mapped] = v;
      }
    }
    if (entry.hours && typeof entry.hours === 'object') {
      for (const [k, v] of Object.entries(entry.hours)) {
        if (typeof v !== 'number') continue;
        const mapped = OLD_OT_KEY_MAP[k] || (VALID_OT_KEYS.includes(k as OtRateKey) ? (k as OtRateKey) : null);
        if (mapped) nextHours[mapped] = v;
      }
    }
    result[month] = { overrides: nextOverrides, hours: nextHours };
  }
  return result;
}

export function createDefaultState(): AppState {
  return {
    settings: {
      annualLeaveTotal: 12,
      gmailEmail: '',
      lastGmailBackup: '',
      reminderEnabled: false,
      reminderTime: '17:30',
      reminderDays: 'workdays',
    },
    salaryConfig: { ...defaultSalaryConfig },
    monthlyPayslips: {},
    currentMonth: monthStrFromDate(todayStr()),
    activeTab: 'grid',
    gridData: createSampleGridData(),
  };
}

export function loadState(): AppState {
  const fallback = createDefaultState();
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw);
    const tab = ['grid', 'salary', 'stats', 'settings'].includes(parsed.activeTab)
      ? parsed.activeTab
      : 'grid';
    const rawSalary = parsed.salaryConfig || {};
    const mergedSalary: SalaryConfig = {
      ...fallback.salaryConfig,
      ...rawSalary,
      otTargetKey: migrateOtKey(rawSalary.otTargetKey, fallback.salaryConfig.otTargetKey),
      sundayTargetKey: migrateOtKey(rawSalary.sundayTargetKey, fallback.salaryConfig.sundayTargetKey),
      holidayTargetKey: migrateOtKey(rawSalary.holidayTargetKey, fallback.salaryConfig.holidayTargetKey),
      enableAutoNightAllowance:
        typeof rawSalary.enableAutoNightAllowance === 'boolean'
          ? rawSalary.enableAutoNightAllowance
          : fallback.salaryConfig.enableAutoNightAllowance,
      nightOtTargetKey: migrateOtKey(
        rawSalary.nightOtTargetKey,
        fallback.salaryConfig.nightOtTargetKey
      ),
      nightSundayTargetKey: migrateOtKey(
        rawSalary.nightSundayTargetKey,
        fallback.salaryConfig.nightSundayTargetKey
      ),
      nightHolidayTargetKey: migrateOtKey(
        rawSalary.nightHolidayTargetKey,
        fallback.salaryConfig.nightHolidayTargetKey
      ),
      insuranceUseBaseSalary:
        typeof rawSalary.insuranceUseBaseSalary === 'boolean'
          ? rawSalary.insuranceUseBaseSalary
          : rawSalary.insuranceBase === undefined || rawSalary.insuranceBase === rawSalary.luongCb,
    };
    return {
      settings: { ...fallback.settings, ...(parsed.settings || {}) },
      salaryConfig: mergedSalary,
      monthlyPayslips: migrateMonthlyPayslips(parsed.monthlyPayslips),
      currentMonth: parsed.currentMonth || monthStrFromDate(todayStr()),
      activeTab: tab,
      gridData:
        parsed.gridData && typeof parsed.gridData === 'object'
          ? parsed.gridData
          : createSampleGridData(),
    };
  } catch {
    return fallback;
  }
}

export function saveState(state: AppState): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
  } catch {
    // Ignore storage errors inside restricted iframes
  }
}

export function parseGridNumeric(val: string | undefined): number {
  if (!val || LEAVE_CODES.includes(val as LeaveCode)) return 0;
  if (val === '✓') return 1;
  const n = Number(val);
  return Number.isNaN(n) ? 0 : n;
}

export function getMonthTotals(gridData: GridDataMap, currentMonth: string): MonthTotals {
  const [y, m] = currentMonth.split('-').map(Number);
  const daysInMonth = new Date(y, m, 0).getDate();
  let dayWorkDays = 0;
  let nightWorkDays = 0;
  let dayOtHours = 0;
  let nightOtHours = 0;
  let daySunVal = 0;
  let nightSunVal = 0;
  let dayHolidayVal = 0;
  let nightHolidayVal = 0;
  const leaves: Record<LeaveCode, number> = { PN: 0, PL: 0, VR: 0, PB: 0, KP: 0 };

  for (let day = 1; day <= daysInMonth; day++) {
    const dateKey = `${y}-${pad2(m)}-${pad2(day)}`;
    const c = gridData[dateKey] || { work: '', ot: '', sun: '', holiday: '' };
    const isNight = c.shift === 'night';

    if (LEAVE_CODES.includes(c.work as LeaveCode)) {
      leaves[c.work as LeaveCode] += 1;
    } else {
      const w = parseGridNumeric(c.work);
      if (isNight) {
        nightWorkDays += w;
      } else {
        dayWorkDays += w;
      }
    }

    const otVal = parseGridNumeric(c.ot);
    const sunVal = parseGridNumeric(c.sun);
    const holVal = parseGridNumeric(c.holiday);

    if (isNight) {
      nightOtHours += otVal;
      nightSunVal += sunVal;
      nightHolidayVal += holVal;
    } else {
      dayOtHours += otVal;
      daySunVal += sunVal;
      dayHolidayVal += holVal;
    }
  }

  const r = (n: number) => Math.round(n * 100) / 100;
  const rDayWork = r(dayWorkDays);
  const rNightWork = r(nightWorkDays);
  const rDayOt = r(dayOtHours);
  const rNightOt = r(nightOtHours);
  const rDaySun = r(daySunVal);
  const rNightSun = r(nightSunVal);
  const rDayHoliday = r(dayHolidayVal);
  const rNightHoliday = r(nightHolidayVal);

  const sumWork = r(rDayWork + rNightWork);
  const sumOt = r(rDayOt + rNightOt);
  const sumSun = r(rDaySun + rNightSun);
  const sumHoliday = r(rDayHoliday + rNightHoliday);
  const paidDays = r(sumWork + leaves.PN + leaves.PL);
  const deductionLeaveDays = leaves.VR + leaves.PB + leaves.KP;

  return {
    sumWork,
    sumOt,
    sumSun,
    sumHoliday,
    dayWorkDays: rDayWork,
    nightWorkDays: rNightWork,
    dayOtHours: rDayOt,
    nightOtHours: rNightOt,
    daySunVal: rDaySun,
    nightSunVal: rNightSun,
    dayHolidayVal: rDayHoliday,
    nightHolidayVal: rNightHoliday,
    leaves,
    paidDays,
    deductionLeaveDays,
  };
}
