import React, { useState } from 'react';
import { ChevronDown, ChevronLeft, ChevronRight, Pencil, Printer, RotateCcw, SlidersHorizontal, X } from 'lucide-react';
import { MonthTotals, MonthlyPayslipInput, OtRateKey, PayslipLineKey, SalaryConfig } from '../types';
import {
  OT_RATE_TIERS,
  PayslipCalculationResult,
  PayslipLineResult,
  formatVnd,
  formatVndFull,
} from '../utils/salary';

interface PayslipViewProps {
  currentMonth: string;
  totals: MonthTotals;
  salaryConfig: SalaryConfig;
  monthlyInput?: MonthlyPayslipInput;
  payslip: PayslipCalculationResult;
  onShiftMonth: (delta: number) => void;
  onOpenSalarySettings: () => void;
  onSetLineOverride: (key: PayslipLineKey, value: number | undefined) => void;
  onSetLineHours: (key: OtRateKey, hours: number | undefined) => void;
  onResetMonthPayslip: () => void;
  onToast: (msg: string) => void;
}

export const PayslipView: React.FC<PayslipViewProps> = ({
  currentMonth,
  totals,
  salaryConfig,
  monthlyInput,
  payslip,
  onShiftMonth,
  onOpenSalarySettings,
  onSetLineOverride,
  onSetLineHours,
  onResetMonthPayslip,
  onToast,
}) => {
  const [editingLine, setEditingLine] = useState<PayslipLineResult | null>(null);
  const [overrideInput, setOverrideInput] = useState('');
  const [hoursInput, setHoursInput] = useState('');
  const [showOtGroup, setShowOtGroup] = useState(true);
  const [showOtherGroup, setShowOtherGroup] = useState(true);

  const [y, m] = currentMonth.split('-');
  const hasAnyOverride =
    Boolean(monthlyInput?.overrides && Object.keys(monthlyInput.overrides).length > 0) ||
    Boolean(monthlyInput?.hours && Object.keys(monthlyInput.hours).length > 0);

  const getTierPercent = (key: OtRateKey) =>
    OT_RATE_TIERS.find((t) => t.key === key)?.percent ?? 150;

  const openLineModal = (line: PayslipLineResult) => {
    setEditingLine(line);
    setOverrideInput(line.isOverridden ? String(line.finalValue) : '');
    if (line.supportsHours) {
      setHoursInput(line.extraHours ? String(line.extraHours) : '');
    } else {
      setHoursInput('');
    }
  };

  const handleSaveLineModal = (e: React.FormEvent) => {
    e.preventDefault();
    if (!editingLine) return;

    if (editingLine.supportsHours) {
      const hTrim = hoursInput.trim();
      const hKey = editingLine.key as OtRateKey;
      if (hTrim === '') {
        onSetLineHours(hKey, undefined);
      } else {
        const parsedH = Number(hTrim);
        if (Number.isNaN(parsedH) || parsedH < 0) {
          onToast('Số giờ không hợp lệ');
          return;
        }
        onSetLineHours(hKey, parsedH);
      }
    }

    const vTrim = overrideInput.trim().replace(/,/g, '');
    if (vTrim === '') {
      onSetLineOverride(editingLine.key, undefined);
    } else {
      const parsedV = Number(vTrim);
      if (Number.isNaN(parsedV) || parsedV < 0) {
        onToast('Số tiền không hợp lệ');
        return;
      }
      onSetLineOverride(editingLine.key, Math.round(parsedV));
    }

    setEditingLine(null);
    onToast(`Đã cập nhật "${editingLine.label}"`);
  };

  const handleResetLineToAuto = () => {
    if (!editingLine) return;
    onSetLineOverride(editingLine.key, undefined);
    if (editingLine.supportsHours) {
      onSetLineHours(editingLine.key as OtRateKey, undefined);
    }
    setEditingLine(null);
    onToast(`Đã khôi phục tính tự động cho "${editingLine.label}"`);
  };

  const renderPayslipRow = (line: PayslipLineResult) => {
    const showHoursTag =
      line.supportsHours && ((line.autoHours || 0) > 0 || (line.extraHours || 0) > 0);
    const totalHrs = (line.autoHours || 0) + (line.extraHours || 0);

    return (
      <button
        key={line.key}
        type="button"
        onClick={() => openLineModal(line)}
        className="w-full grid grid-cols-[1fr_132px] sm:grid-cols-[1fr_160px] text-left border-b border-slate-400 hover:bg-slate-50 active:bg-slate-100 transition-colors focus-visible:outline-2 focus-visible:outline-indigo-600"
      >
        <div className="px-2.5 py-2 border-r border-slate-500 flex items-center justify-between gap-2 min-w-0">
          <span className="text-[13px] font-medium text-slate-900 leading-snug truncate">
            {line.label}
          </span>
          <span className="inline-flex items-center gap-1 shrink-0 text-[10px] text-slate-400">
            {line.workDaysTag && (
              <span className="font-mono-num text-slate-600 font-semibold">{line.workDaysTag}</span>
            )}
            {showHoursTag && <span className="font-mono-num text-slate-600 font-semibold">{totalHrs}h</span>}
            {line.isOverridden && <span className="text-indigo-600 font-semibold">Sửa tay</span>}
            <Pencil className="w-3 h-3 opacity-50 no-print" />
          </span>
        </div>
        <div className="px-2.5 py-2 text-right font-mono-num text-[13px] font-semibold text-slate-900 flex items-center justify-end">
          {formatVnd(line.finalValue)}
        </div>
      </button>
    );
  };

  return (
    <div className="max-w-2xl mx-auto space-y-4">
      {/* Top Action Bar */}
      <div className="no-print bg-white rounded-2xl border border-slate-200 p-3.5 sm:p-4 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => onShiftMonth(-1)}
              aria-label="Tháng trước"
              className="min-w-[40px] min-h-[40px] flex items-center justify-center rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-700"
            >
              <ChevronLeft className="w-4 h-4" />
            </button>
            <div>
              <div className="text-sm font-bold text-slate-900 font-mono-num">
                Phiếu lương {m}/{y}
              </div>
              <div className="text-[11px] text-slate-500 font-mono-num">
                {salaryConfig.prorateByWorkDays
                  ? `Theo công: ${totals.paidDays}/${salaryConfig.standardWorkDays}`
                  : 'Cố định đủ tháng'}{' '}
                · Lương CB: {formatVndFull(salaryConfig.luongCb)} · 1h:{' '}
                {formatVndFull(payslip.hourlyBase)}
              </div>
            </div>
            <button
              type="button"
              onClick={() => onShiftMonth(1)}
              aria-label="Tháng sau"
              className="min-w-[40px] min-h-[40px] flex items-center justify-center rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-700"
            >
              <ChevronRight className="w-4 h-4" />
            </button>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onOpenSalarySettings}
              className="min-h-[40px] px-3 rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-800 text-xs font-bold inline-flex items-center gap-1.5 whitespace-nowrap"
            >
              <SlidersHorizontal className="w-3.5 h-3.5" />
              <span>Mức lương</span>
            </button>
            {hasAnyOverride && (
              <button
                type="button"
                onClick={() => {
                  onResetMonthPayslip();
                  onToast('Đã đồng bộ lại toàn bộ theo bảng công & cài đặt');
                }}
                className="min-h-[40px] px-3 rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-700 text-xs font-bold inline-flex items-center gap-1.5 whitespace-nowrap"
              >
                <RotateCcw className="w-3.5 h-3.5" />
                <span>Đồng bộ lại</span>
              </button>
            )}
            <button
              type="button"
              onClick={() => window.print()}
              className="min-h-[40px] px-3.5 rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-bold inline-flex items-center gap-1.5 whitespace-nowrap"
            >
              <Printer className="w-3.5 h-3.5" />
              <span>In phiếu</span>
            </button>
          </div>
        </div>

        {/* Live Attendance Sync Summary Strip */}
        <div className="border-t border-slate-100 pt-2.5 grid grid-cols-2 sm:grid-cols-4 gap-2 text-[11px]">
          <div className="bg-amber-50 border border-amber-200 rounded-xl px-2.5 py-1.5 flex items-center justify-between gap-1">
            <span className="text-amber-900 font-medium truncate">
              Công{totals.nightWorkDays > 0 ? ` (${totals.nightWorkDays} đêm)` : ''}
            </span>
            <span className="font-extrabold text-amber-950 font-mono-num">{totals.paidDays}</span>
          </div>
          <div className="bg-lime-50 border border-lime-200 rounded-xl px-2.5 py-1.5 flex items-center justify-between gap-1">
            <span className="text-lime-900 font-medium truncate">
              TC ({getTierPercent(salaryConfig.otTargetKey)}%
              {totals.nightOtHours > 0 ? `/${getTierPercent(salaryConfig.nightOtTargetKey)}%` : ''})
            </span>
            <span className="font-extrabold text-lime-950 font-mono-num">{totals.sumOt}h</span>
          </div>
          <div className="bg-cyan-50 border border-cyan-200 rounded-xl px-2.5 py-1.5 flex items-center justify-between gap-1">
            <span className="text-cyan-900 font-medium truncate">
              CN ({getTierPercent(salaryConfig.sundayTargetKey)}%
              {totals.nightSunVal > 0 ? `/${getTierPercent(salaryConfig.nightSundayTargetKey)}%` : ''})
            </span>
            <span className="font-extrabold text-cyan-950 font-mono-num">
              {totals.sumSun}
              {salaryConfig.sundayMode === 'days' ? 'd' : 'h'}
            </span>
          </div>
          <div className="bg-violet-50 border border-violet-200 rounded-xl px-2.5 py-1.5 flex items-center justify-between gap-1">
            <span className="text-violet-900 font-medium truncate">
              Lễ ({getTierPercent(salaryConfig.holidayTargetKey)}%
              {totals.nightHolidayVal > 0 ? `/${getTierPercent(salaryConfig.nightHolidayTargetKey)}%` : ''})
            </span>
            <span className="font-extrabold text-violet-950 font-mono-num">
              {totals.sumHoliday}
              {salaryConfig.holidayMode === 'days' ? 'd' : 'h'}
            </span>
          </div>
        </div>
      </div>

      {/* Payslip Ledger Sheet */}
      <div className="space-y-2">
        <div className="bg-white border-2 border-slate-800 shadow-sm overflow-hidden">
          {/* Số ngày công (bổ sung trên phiếu lương) */}
          <div className="grid grid-cols-[1fr_132px] sm:grid-cols-[1fr_160px] bg-amber-50 border-b-2 border-slate-700 text-[13px] text-slate-900">
            <div className="px-2.5 py-2 border-r border-slate-600 flex items-center justify-between gap-2">
              <span className="font-bold">Số ngày công</span>
              <span className="text-[11px] text-slate-600 font-mono-num">
                Ngày: {totals.dayWorkDays}
                {totals.nightWorkDays > 0 ? ` · Đêm: ${totals.nightWorkDays}` : ''}
                {totals.leaves.PN + totals.leaves.PL > 0
                  ? ` · PN/Lễ: ${totals.leaves.PN + totals.leaves.PL}`
                  : ''}
              </span>
            </div>
            <div className="px-2.5 py-2 text-right font-extrabold font-mono-num">
              {totals.paidDays} / {salaryConfig.standardWorkDays} công
            </div>
          </div>

          {/* Section 1 Header: MỨC LƯƠNG | THÀNH TIỀN */}
          <div className="grid grid-cols-[1fr_132px] sm:grid-cols-[1fr_160px] bg-slate-100 border-b-2 border-slate-700 font-extrabold text-[13px] text-slate-900">
            <div className="px-2.5 py-2 border-r border-slate-600 text-center tracking-wide">
              MỨC LƯƠNG
            </div>
            <div className="px-2.5 py-2 text-center tracking-wide">THÀNH TIỀN</div>
          </div>

          <div>{payslip.salaryLines.map(renderPayslipRow)}</div>

          {/* TỔNG LƯƠNG */}
          <div className="grid grid-cols-[1fr_132px] sm:grid-cols-[1fr_160px] bg-slate-100 border-b-2 border-slate-700 font-extrabold text-[13px] text-slate-900">
            <div className="px-2.5 py-2 border-r border-slate-600 text-center">TỔNG LƯƠNG</div>
            <div className="px-2.5 py-2 text-right font-mono-num">
              {formatVndFull(payslip.tongLuong)}
            </div>
          </div>

          {/* Section 2 Header: TĂNG CA | THÀNH TIỀN */}
          <button
            type="button"
            onClick={() => setShowOtGroup((prev) => !prev)}
            className="w-full grid grid-cols-[1fr_132px] sm:grid-cols-[1fr_160px] bg-lime-50 hover:bg-lime-100/70 border-b-2 border-slate-700 font-extrabold text-[13px] text-slate-900 transition-colors"
          >
            <div className="px-2.5 py-2 border-r border-slate-600 flex items-center justify-center gap-1.5 tracking-wide">
              <span>TĂNG CA</span>
              <ChevronDown
                className={`w-3.5 h-3.5 text-slate-600 transition-transform no-print ${
                  showOtGroup ? 'rotate-180' : ''
                }`}
              />
            </div>
            <div className="px-2.5 py-2 text-center tracking-wide">THÀNH TIỀN</div>
          </button>

          <div className={showOtGroup ? 'block' : 'hidden print:block'}>
            {payslip.otLines.map(renderPayslipRow)}
          </div>

          {/* TỔNG TĂNG CA */}
          <div className="grid grid-cols-[1fr_132px] sm:grid-cols-[1fr_160px] bg-lime-50/60 border-b-2 border-slate-700 font-extrabold text-[13px] text-slate-900">
            <div className="px-2.5 py-2 border-r border-slate-600 text-center">TỔNG TĂNG CA</div>
            <div className="px-2.5 py-2 text-right font-mono-num">
              {formatVndFull(payslip.tongTangCa)}
            </div>
          </div>

          {/* Section 3 Header: KHOẢN KHÁC | THÀNH TIỀN */}
          <button
            type="button"
            onClick={() => setShowOtherGroup((prev) => !prev)}
            className="w-full grid grid-cols-[1fr_132px] sm:grid-cols-[1fr_160px] bg-slate-100 hover:bg-slate-200/70 border-b-2 border-slate-700 font-extrabold text-[13px] text-slate-900 transition-colors"
          >
            <div className="px-2.5 py-2 border-r border-slate-600 flex items-center justify-center gap-1.5 tracking-wide">
              <span>KHOẢN KHÁC</span>
              <ChevronDown
                className={`w-3.5 h-3.5 text-slate-600 transition-transform no-print ${
                  showOtherGroup ? 'rotate-180' : ''
                }`}
              />
            </div>
            <div className="px-2.5 py-2 text-center tracking-wide">THÀNH TIỀN</div>
          </button>

          <div className={showOtherGroup ? 'block' : 'hidden print:block'}>
            {payslip.otherLines.map(renderPayslipRow)}
          </div>

          {/* TỔNG KHOẢN KHÁC */}
          <div className="grid grid-cols-[1fr_132px] sm:grid-cols-[1fr_160px] bg-slate-100/80 border-b-2 border-slate-700 font-extrabold text-[13px] text-slate-900">
            <div className="px-2.5 py-2 border-r border-slate-600 text-center">TỔNG KHOẢN KHÁC</div>
            <div className="px-2.5 py-2 text-right font-mono-num">
              {formatVndFull(payslip.tongKhoanKhac)}
            </div>
          </div>

          {/* TỔNG THU NHẬP */}
          <div className="grid grid-cols-[1fr_132px] sm:grid-cols-[1fr_160px] bg-slate-100 border-b-2 border-slate-700 font-extrabold text-[13px] text-slate-900">
            <div className="px-2.5 py-2 border-r border-slate-600">TỔNG THU NHẬP</div>
            <div className="px-2.5 py-2 text-right font-mono-num">
              {formatVndFull(payslip.tongThuNhap)}
            </div>
          </div>

          <div>{payslip.deductionLines.map(renderPayslipRow)}</div>

          {/* THỰC LÃNH (Highlighted Yellow Row matching photo) */}
          <div className="grid grid-cols-[1fr_132px] sm:grid-cols-[1fr_160px] bg-yellow-300 border-t-2 border-slate-800 font-extrabold text-sm text-slate-950">
            <div className="px-2.5 py-2.5 border-r border-slate-700 tracking-wide">
              THỰC LÃNH
            </div>
            <div className="px-2.5 py-2.5 text-right font-mono-num">
              {formatVndFull(payslip.thucLanh)}
            </div>
          </div>
        </div>

        <p className="no-print text-[11px] text-slate-500 px-1">
          Chạm vào từng dòng trên phiếu để nhập thêm giờ hoặc chỉnh số tiền riêng tháng {m}/{y}.
        </p>
      </div>

      {/* Modal: Edit Single Payslip Row */}
      {editingLine && (
        <div
          className="fixed inset-0 z-50 bg-slate-900/50 backdrop-blur-xs flex items-center justify-center p-4"
          onClick={() => setEditingLine(null)}
        >
          <div
            className="bg-white w-full max-w-sm rounded-2xl p-4 sm:p-5 space-y-4 shadow-2xl border border-slate-200"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-start justify-between gap-2">
              <div>
                <h3 className="text-sm font-bold text-slate-900">{editingLine.label}</h3>
                <p className="text-xs text-slate-500 mt-0.5">{editingLine.hint}</p>
              </div>
              <button
                type="button"
                onClick={() => setEditingLine(null)}
                aria-label="Đóng"
                className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-lg text-slate-400 hover:bg-slate-100 hover:text-slate-700"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <div className="bg-slate-50 border border-slate-200 rounded-xl px-3 py-2.5 flex items-center justify-between text-xs">
              <span className="text-slate-600">Tính tự động hiện tại</span>
              <span className="font-bold text-slate-900 font-mono-num">
                {formatVndFull(editingLine.autoValue)} đ
              </span>
            </div>

            <form onSubmit={handleSaveLineModal} className="space-y-3">
              {editingLine.supportsHours && (
                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    {editingLine.autoHours && editingLine.autoHours > 0
                      ? `Giờ nhập thêm (đã có ${editingLine.autoHours}h từ bảng công)`
                      : `Số giờ (mức ${editingLine.percent}%)`}
                  </label>
                  <input
                    type="number"
                    step="0.5"
                    min="0"
                    value={hoursInput}
                    onChange={(e) => setHoursInput(e.target.value)}
                    placeholder="0"
                    className="w-full border border-slate-200 rounded-xl px-3 py-2.5 text-sm font-mono-num focus:outline-none focus:ring-2 focus:ring-slate-900"
                  />
                </div>
              )}

              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">
                  Ghi đè số tiền tháng {m}/{y} (VNĐ) — để trống nếu tính tự động
                </label>
                <input
                  type="number"
                  step="1000"
                  min="0"
                  value={overrideInput}
                  onChange={(e) => setOverrideInput(e.target.value)}
                  placeholder={`Tự động: ${formatVndFull(editingLine.autoValue)}`}
                  className="w-full border border-slate-200 rounded-xl px-3 py-2.5 text-sm font-mono-num focus:outline-none focus:ring-2 focus:ring-slate-900"
                />
              </div>

              <div className="flex gap-2 pt-1">
                {(editingLine.isOverridden || (editingLine.extraHours || 0) > 0) && (
                  <button
                    type="button"
                    onClick={handleResetLineToAuto}
                    className="min-h-[44px] px-3 rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-700 text-xs font-bold"
                  >
                    Dùng tự động
                  </button>
                )}
                <button
                  type="submit"
                  className="flex-1 min-h-[44px] rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-bold"
                >
                  Lưu thay đổi
                </button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
};
