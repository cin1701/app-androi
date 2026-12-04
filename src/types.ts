export type LeaveCode = 'PN' | 'PL' | 'VR' | 'PB' | 'KP';

export const LEAVE_CODES: LeaveCode[] = ['PN', 'PL', 'VR', 'PB', 'KP'];

export type TabId = 'grid' | 'salary' | 'stats' | 'settings';

export type OtRateKey =
  | 'phuCapCaDem30'
  | 'ot100'
  | 'ot150'
  | 'ot200'
  | 'ot210'
  | 'ot270'
  | 'ot300'
  | 'ot400';

export type WorkShift = 'day' | 'night';

export interface GridDayCell {
  work: string;
  ot: string;
  sun: string;
  holiday?: string;
  shift?: WorkShift;
}

export type GridDataMap = Record<string, GridDayCell>;

export interface AppSettings {
  annualLeaveTotal: number;
  gmailEmail: string;
  lastGmailBackup: string;
  reminderEnabled: boolean;
  reminderTime: string;
  reminderDays: 'workdays' | 'everyday';
}

export interface SalaryConfig {
  standardWorkDays: number;
  hoursPerDay: number;
  prorateByWorkDays: boolean;
  prorateAllowancesByWorkDays: boolean;
  deductAttendanceOnLeave: boolean;
  otTargetKey: OtRateKey;
  sundayMode: 'hours' | 'days';
  sundayTargetKey: OtRateKey;
  holidayMode: 'hours' | 'days';
  holidayTargetKey: OtRateKey;
  // Đồng bộ Ca đêm
  enableAutoNightAllowance: boolean;
  nightOtTargetKey: OtRateKey;
  nightSundayTargetKey: OtRateKey;
  nightHolidayTargetKey: OtRateKey;
  // Mức lương cơ bản & phụ cấp (định mức tháng)
  luongCb: number;
  phuCapKyNang: number;
  phuCapCv: number;
  phuCapTrachNhiem: number;
  hoTroDiLai: number;
  hoTroNhaO: number;
  chuyenCan: number;
  troCapSinhHoat: number;
  lienLac: number;
  thamNien: number;
  hieuSuat: number;
  // Khoản khác định mức
  mealAllowancePerDay: number;
  // Khấu trừ định mức
  enableInsurance: boolean;
  insuranceUseBaseSalary: boolean;
  insuranceBase: number;
  enableTruyBhyt: boolean;
  congDoan: number;
  thueTncnDefault: number;
  khauTruDefault: number;
}

export type PayslipLineKey =
  // Mức lương
  | 'luongCb'
  | 'phuCapKyNang'
  | 'phuCapCv'
  | 'phuCapTrachNhiem'
  | 'hoTroDiLai'
  | 'hoTroNhaO'
  | 'chuyenCan'
  | 'troCapSinhHoat'
  | 'lienLac'
  | 'thamNien'
  | 'hieuSuat'
  // Khoản khác
  | OtRateKey
  | 'tienCom'
  | 'tienThuong'
  | 'buKhac'
  | 'tienPhepNamConLai'
  | 'troCapKinhNguyet'
  // Khấu trừ
  | 'truBhxh'
  | 'truyBhyt'
  | 'congDoan'
  | 'thueTncn'
  | 'khauTru';

export interface MonthlyPayslipInput {
  /** Giá trị nhập tay ghi đè (VND) theo từng dòng */
  overrides: Partial<Record<PayslipLineKey, number>>;
  /** Số giờ nhập thêm / tùy chỉnh cho các dòng tăng ca & ca đêm */
  hours: Partial<Record<OtRateKey, number>>;
}

export interface AppState {
  settings: AppSettings;
  salaryConfig: SalaryConfig;
  monthlyPayslips: Record<string, MonthlyPayslipInput>;
  currentMonth: string; // YYYY-MM
  activeTab: TabId;
  gridData: GridDataMap;
}

export interface MonthTotals {
  sumWork: number;
  sumOt: number;
  sumSun: number;
  sumHoliday: number;
  dayWorkDays: number;
  nightWorkDays: number;
  dayOtHours: number;
  nightOtHours: number;
  daySunVal: number;
  nightSunVal: number;
  dayHolidayVal: number;
  nightHolidayVal: number;
  leaves: Record<LeaveCode, number>;
  paidDays: number;
  deductionLeaveDays: number;
}
