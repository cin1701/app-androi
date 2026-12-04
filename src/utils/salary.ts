import {
  MonthTotals,
  MonthlyPayslipInput,
  OtRateKey,
  PayslipLineKey,
  SalaryConfig,
} from '../types';

export interface PayslipLineResult {
  key: PayslipLineKey;
  label: string;
  section: 'salary' | 'ot' | 'other' | 'deduction';
  autoValue: number;
  finalValue: number;
  isOverridden: boolean;
  hint: string;
  supportsHours?: boolean;
  percent?: number;
  autoHours?: number;
  extraHours?: number;
  workDaysTag?: string;
}

export interface PayslipCalculationResult {
  lines: PayslipLineResult[];
  salaryLines: PayslipLineResult[];
  otLines: PayslipLineResult[];
  otherLines: PayslipLineResult[];
  deductionLines: PayslipLineResult[];
  tongLuong: number;
  tongTangCa: number;
  tongKhoanKhac: number;
  tongThuNhap: number;
  tongKhauTru: number;
  thucLanh: number;
  dailyBase: number;
  hourlyBase: number;
  workRatio: number;
}

export const OT_RATE_TIERS: { key: OtRateKey; label: string; percent: number }[] = [
  { key: 'ot100', label: 'Tăng ca 100%', percent: 100 },
  { key: 'ot150', label: 'Tăng ca 150%', percent: 150 },
  { key: 'ot200', label: 'Tăng ca 200%', percent: 200 },
  { key: 'ot210', label: 'Tăng ca 210%', percent: 210 },
  { key: 'ot270', label: 'Tăng ca 270%', percent: 270 },
  { key: 'ot300', label: 'Tăng ca 300%', percent: 300 },
  { key: 'ot400', label: 'Tăng ca 400%', percent: 400 },
  { key: 'phuCapCaDem30', label: 'Phụ cấp ca đêm 30%', percent: 30 },
];

export function formatVnd(amount: number): string {
  const rounded = Math.round(amount);
  if (rounded === 0) return '-';
  return rounded.toLocaleString('en-US');
}

export function formatVndFull(amount: number): string {
  return Math.round(amount).toLocaleString('en-US');
}

export function calculatePayslip(
  totals: MonthTotals,
  config: SalaryConfig,
  monthlyInput?: MonthlyPayslipInput
): PayslipCalculationResult {
  const overrides = monthlyInput?.overrides || {};
  const hoursInput = monthlyInput?.hours || {};

  const stdDays = config.standardWorkDays > 0 ? config.standardWorkDays : 26;
  const hrsPerDay = config.hoursPerDay > 0 ? config.hoursPerDay : 8;
  const workRatio = config.prorateByWorkDays ? totals.paidDays / stdDays : 1;
  const dailyBase = stdDays > 0 ? config.luongCb / stdDays : 0;
  const hourlyBase = stdDays > 0 && hrsPerDay > 0 ? config.luongCb / stdDays / hrsPerDay : 0;

  const prorateBase = (monthlyAmount: number): number => {
    if (monthlyAmount <= 0) return 0;
    if (config.prorateByWorkDays && totals.paidDays <= 0) return 0;
    return Math.round(monthlyAmount * workRatio);
  };

  const prorateAllowance = (monthlyAmount: number): number => {
    if (monthlyAmount <= 0) return 0;
    if (config.prorateByWorkDays && totals.paidDays <= 0) return 0;
    if (config.prorateByWorkDays && config.prorateAllowancesByWorkDays) {
      return Math.round(monthlyAmount * workRatio);
    }
    return Math.round(monthlyAmount);
  };

  const chuyenCanAuto = (() => {
    if (config.chuyenCan <= 0) return 0;
    if (config.prorateByWorkDays && totals.paidDays <= 0) return 0;
    if (config.deductAttendanceOnLeave && totals.deductionLeaveDays > 0) return 0;
    return Math.round(config.chuyenCan);
  })();

  const dayOtHours = totals.dayOtHours;
  const nightOtHours = totals.nightOtHours;
  const daySunHours =
    config.sundayMode === 'days' ? totals.daySunVal * hrsPerDay : totals.daySunVal;
  const nightSunHours =
    config.sundayMode === 'days' ? totals.nightSunVal * hrsPerDay : totals.nightSunVal;
  const dayHolidayHours =
    config.holidayMode === 'days' ? totals.dayHolidayVal * hrsPerDay : totals.dayHolidayVal;
  const nightHolidayHours =
    config.holidayMode === 'days' ? totals.nightHolidayVal * hrsPerDay : totals.nightHolidayVal;
  const nightBaseAllowanceHours =
    config.enableAutoNightAllowance ? totals.nightWorkDays * hrsPerDay : 0;

  const otTarget = config.otTargetKey || 'ot150';
  const sundayTarget = config.sundayTargetKey || 'ot200';
  const holidayTarget = config.holidayTargetKey || 'ot300';
  const nightOtTarget = config.nightOtTargetKey || 'ot210';
  const nightSundayTarget = config.nightSundayTargetKey || 'ot270';
  const nightHolidayTarget = config.nightHolidayTargetKey || 'ot400';

  const getAutoHoursForKey = (key: OtRateKey): number => {
    let h = 0;
    if (key === 'phuCapCaDem30') h += nightBaseAllowanceHours;
    if (otTarget === key) h += dayOtHours;
    if (sundayTarget === key) h += daySunHours;
    if (holidayTarget === key) h += dayHolidayHours;
    if (nightOtTarget === key) h += nightOtHours;
    if (nightSundayTarget === key) h += nightSunHours;
    if (nightHolidayTarget === key) h += nightHolidayHours;
    return Math.round(h * 100) / 100;
  };

  const makeLine = (
    key: PayslipLineKey,
    label: string,
    section: 'salary' | 'ot' | 'other' | 'deduction',
    autoValue: number,
    hint: string,
    extra?: {
      supportsHours?: boolean;
      percent?: number;
      autoHours?: number;
      extraHours?: number;
      workDaysTag?: string;
    }
  ): PayslipLineResult => {
    const hasOverride = typeof overrides[key] === 'number' && !Number.isNaN(overrides[key]);
    const finalValue = hasOverride ? Math.round(overrides[key]!) : Math.round(autoValue);
    return {
      key,
      label,
      section,
      autoValue: Math.round(autoValue),
      finalValue,
      isOverridden: hasOverride,
      hint,
      ...extra,
    };
  };

  const allowanceRatioText =
    config.prorateByWorkDays && config.prorateAllowancesByWorkDays
      ? `${totals.paidDays}/${stdDays} công`
      : 'Cố định đủ tháng';

  const salaryLines: PayslipLineResult[] = [
    makeLine(
      'luongCb',
      'Lương CB',
      'salary',
      prorateBase(config.luongCb),
      config.prorateByWorkDays
        ? `${formatVndFull(dailyBase)} đ/ngày × ${totals.paidDays} công (${formatVndFull(config.luongCb)} ÷ ${stdDays})`
        : `${formatVndFull(config.luongCb)} · Cố định đủ tháng`,
      {
        workDaysTag:
          totals.nightWorkDays > 0
            ? `${totals.paidDays} công (${totals.nightWorkDays} đêm)`
            : `${totals.paidDays} công`,
      }
    ),
    makeLine(
      'phuCapKyNang',
      'Phụ cấp kỹ năng',
      'salary',
      prorateAllowance(config.phuCapKyNang),
      `${formatVndFull(config.phuCapKyNang)} × ${allowanceRatioText}`
    ),
    makeLine(
      'phuCapCv',
      'Phụ cấp CV',
      'salary',
      prorateAllowance(config.phuCapCv),
      `${formatVndFull(config.phuCapCv)} × ${allowanceRatioText}`
    ),
    makeLine(
      'phuCapTrachNhiem',
      'Phụ cấp Trách nhiệm',
      'salary',
      prorateAllowance(config.phuCapTrachNhiem),
      `${formatVndFull(config.phuCapTrachNhiem)} × ${allowanceRatioText}`
    ),
    makeLine(
      'hoTroDiLai',
      'Hỗ trợ đi lại',
      'salary',
      prorateAllowance(config.hoTroDiLai),
      `${formatVndFull(config.hoTroDiLai)} × ${allowanceRatioText}`
    ),
    makeLine(
      'hoTroNhaO',
      'Hỗ trợ Nhà ở',
      'salary',
      prorateAllowance(config.hoTroNhaO),
      `${formatVndFull(config.hoTroNhaO)} × ${allowanceRatioText}`
    ),
    makeLine(
      'chuyenCan',
      'Chuyên cần',
      'salary',
      chuyenCanAuto,
      config.prorateByWorkDays && totals.paidDays <= 0
        ? 'Chưa có công trong tháng'
        : config.deductAttendanceOnLeave && totals.deductionLeaveDays > 0
          ? `Trừ chuyên cần (${totals.deductionLeaveDays} ngày nghỉ VR/PB/KP)`
          : 'Đủ chuyên cần tháng'
    ),
    makeLine(
      'troCapSinhHoat',
      'Trợ cấp sinh hoạt',
      'salary',
      prorateAllowance(config.troCapSinhHoat),
      `${formatVndFull(config.troCapSinhHoat)} × ${allowanceRatioText}`
    ),
    makeLine(
      'lienLac',
      'Liên Lạc',
      'salary',
      prorateAllowance(config.lienLac),
      `${formatVndFull(config.lienLac)} × ${allowanceRatioText}`
    ),
    makeLine(
      'thamNien',
      'Thâm niên',
      'salary',
      prorateAllowance(config.thamNien),
      `${formatVndFull(config.thamNien)} × ${allowanceRatioText}`
    ),
    makeLine(
      'hieuSuat',
      'Hiệu suất',
      'salary',
      prorateAllowance(config.hieuSuat),
      `${formatVndFull(config.hieuSuat)} × ${allowanceRatioText}`
    ),
  ];

  const otLines: PayslipLineResult[] = OT_RATE_TIERS.map((tier) => {
    const autoHrs = getAutoHoursForKey(tier.key);
    const extraHrs = Number(hoursInput[tier.key]) || 0;
    const totalHrs = autoHrs + extraHrs;
    const amount = totalHrs * hourlyBase * (tier.percent / 100);
    return makeLine(
      tier.key,
      tier.label,
      'ot',
      amount,
      `${totalHrs} giờ × ${formatVndFull(hourlyBase)} × ${tier.percent}%`,
      {
        supportsHours: true,
        percent: tier.percent,
        autoHours: autoHrs,
        extraHours: extraHrs,
      }
    );
  });

  const otherLines: PayslipLineResult[] = [
    makeLine(
      'tienCom',
      'Tiền cơm',
      'other',
      totals.sumWork * config.mealAllowancePerDay,
      `${totals.sumWork} ngày đi làm × ${formatVndFull(config.mealAllowancePerDay)}`
    ),
    makeLine('tienThuong', 'Tiền thưởng', 'other', 0, 'Nhập thưởng tháng nếu có'),
    makeLine('buKhac', 'Bù Khác', 'other', 0, 'Nhập khoản bù khác nếu có'),
    makeLine('tienPhepNamConLai', 'Tiền Phép năm còn lại', 'other', 0, 'Thanh toán phép năm tồn'),
    makeLine(
      'troCapKinhNguyet',
      'Trợ cấp ngày kinh nguyệt công nhân nữ',
      'other',
      0,
      'Nhập nếu được hưởng'
    ),
  ];

  const effectiveInsuranceBase = config.insuranceUseBaseSalary
    ? config.luongCb
    : config.insuranceBase;
  const hasWorkOrFixed = !config.prorateByWorkDays || totals.paidDays > 0;

  const bhxhAuto =
    config.enableInsurance && hasWorkOrFixed
      ? Math.round(effectiveInsuranceBase * 0.105)
      : 0;
  const truyBhytAuto =
    config.enableTruyBhyt && hasWorkOrFixed
      ? Math.round(effectiveInsuranceBase * 0.045)
      : 0;
  const congDoanAuto = hasWorkOrFixed ? config.congDoan : 0;
  const thueTncnAuto = hasWorkOrFixed ? config.thueTncnDefault : 0;
  const khauTruAuto = hasWorkOrFixed ? config.khauTruDefault : 0;

  const deductionLines: PayslipLineResult[] = [
    makeLine(
      'truBhxh',
      'Trừ BHXH, YT, TN (10.5%)',
      'deduction',
      bhxhAuto,
      config.enableInsurance
        ? `10.5% × ${formatVndFull(effectiveInsuranceBase)}`
        : 'Đang tắt đóng BHXH'
    ),
    makeLine(
      'truyBhyt',
      'Truy BHYT 4.5%',
      'deduction',
      truyBhytAuto,
      config.enableTruyBhyt
        ? `4.5% × ${formatVndFull(effectiveInsuranceBase)}`
        : 'Đang tắt truy thu BHYT 4.5%'
    ),
    makeLine('congDoan', 'Công Đoàn', 'deduction', congDoanAuto, 'Đoàn phí hàng tháng'),
    makeLine(
      'thueTncn',
      'Tổng Thuế TNCN',
      'deduction',
      thueTncnAuto,
      thueTncnAuto > 0 ? 'Theo mức cài đặt mặc định' : 'Nhập thuế TNCN nếu phát sinh'
    ),
    makeLine(
      'khauTru',
      'Khấu trừ',
      'deduction',
      khauTruAuto,
      khauTruAuto > 0 ? 'Theo mức cài đặt mặc định' : 'Các khoản khấu trừ khác'
    ),
  ];

  const tongLuong = salaryLines.reduce((acc, item) => acc + item.finalValue, 0);
  const tongTangCa = otLines.reduce((acc, item) => acc + item.finalValue, 0);
  const tongKhoanKhac = otherLines.reduce((acc, item) => acc + item.finalValue, 0);
  const tongThuNhap = tongLuong + tongTangCa + tongKhoanKhac;
  const tongKhauTru = deductionLines.reduce((acc, item) => acc + item.finalValue, 0);
  const thucLanh = tongThuNhap - tongKhauTru;

  return {
    lines: [...salaryLines, ...otLines, ...otherLines, ...deductionLines],
    salaryLines,
    otLines,
    otherLines,
    deductionLines,
    tongLuong,
    tongTangCa,
    tongKhoanKhac,
    tongThuNhap,
    tongKhauTru,
    thucLanh,
    dailyBase,
    hourlyBase,
    workRatio,
  };
}
