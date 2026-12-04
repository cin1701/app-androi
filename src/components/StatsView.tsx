import React from 'react';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { MonthTotals } from '../types';
import { PayslipCalculationResult, formatVndFull } from '../utils/salary';

interface StatsViewProps {
  currentMonth: string;
  totals: MonthTotals;
  annualLeaveTotal: number;
  payslip: PayslipCalculationResult;
  onShiftMonth: (delta: number) => void;
}

export const StatsView: React.FC<StatsViewProps> = ({
  currentMonth,
  totals,
  annualLeaveTotal,
  payslip,
  onShiftMonth,
}) => {
  const [y, m] = currentMonth.split('-');
  const annualLeft = Math.max(0, annualLeaveTotal - totals.leaves.PN);

  return (
    <div className="grid grid-cols-1 lg:grid-cols-12 gap-5 items-start">
      <div className="lg:col-span-7 bg-white rounded-2xl p-4 sm:p-5 border border-slate-200 space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-base font-bold text-slate-900">Thống kê tháng</h2>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => onShiftMonth(-1)}
              aria-label="Tháng trước"
              className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-700"
            >
              <ChevronLeft className="w-4 h-4" />
            </button>
            <span className="text-xs font-bold text-slate-900 bg-slate-100 px-3 py-1.5 rounded-xl font-mono-num">
              {m}/{y}
            </span>
            <button
              type="button"
              onClick={() => onShiftMonth(1)}
              aria-label="Tháng sau"
              className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-700"
            >
              <ChevronRight className="w-4 h-4" />
            </button>
          </div>
        </div>

        <div className="grid grid-cols-2 sm:grid-cols-4 gap-2.5">
          <div className="p-3 rounded-xl bg-amber-50 border border-amber-200">
            <div className="text-[11px] text-amber-800 font-medium">Ngày công</div>
            <div className="text-xl font-extrabold text-amber-950 font-mono-num mt-0.5">
              {totals.sumWork}
            </div>
            {totals.nightWorkDays > 0 && (
              <div className="text-[10px] text-indigo-800 font-semibold font-mono-num mt-0.5">
                {totals.dayWorkDays} ngày · {totals.nightWorkDays} đêm
              </div>
            )}
          </div>
          <div className="p-3 rounded-xl bg-lime-50 border border-lime-200">
            <div className="text-[11px] text-lime-800 font-medium">Tăng ca</div>
            <div className="text-xl font-extrabold text-lime-950 font-mono-num mt-0.5">
              {totals.sumOt}h
            </div>
            {totals.nightOtHours > 0 && (
              <div className="text-[10px] text-indigo-800 font-semibold font-mono-num mt-0.5">
                {totals.dayOtHours}h ngày · {totals.nightOtHours}h đêm
              </div>
            )}
          </div>
          <div className="p-3 rounded-xl bg-cyan-50 border border-cyan-200">
            <div className="text-[11px] text-cyan-800 font-medium">Chủ nhật</div>
            <div className="text-xl font-extrabold text-cyan-950 font-mono-num mt-0.5">
              {totals.sumSun}
            </div>
          </div>
          <div className="p-3 rounded-xl bg-violet-50 border border-violet-200">
            <div className="text-[11px] text-violet-800 font-medium">Làm lễ</div>
            <div className="text-xl font-extrabold text-violet-950 font-mono-num mt-0.5">
              {totals.sumHoliday}
            </div>
          </div>
        </div>

        <div className="space-y-1 pt-2">
          <h3 className="text-xs font-bold text-slate-500 pb-1">Chi tiết nghỉ phép & chuyên cần</h3>
          <div className="divide-y divide-slate-100 text-xs">
            <div className="flex justify-between py-2.5">
              <span className="text-emerald-700 font-semibold">
                Tổng công hưởng lương (Công + PN + Lễ)
              </span>
              <span className="font-extrabold text-emerald-700 font-mono-num">
                {totals.paidDays} ngày
              </span>
            </div>
            <div className="flex justify-between py-2.5">
              <span className="text-slate-600">Phép năm (PN) — hưởng lương, không trừ CC</span>
              <span className="font-bold text-blue-700 font-mono-num">
                {totals.leaves.PN} ngày (còn {annualLeft}/{annualLeaveTotal})
              </span>
            </div>
            <div className="flex justify-between py-2.5">
              <span className="text-slate-600">Nghỉ lễ (PL) — hưởng lương, không trừ CC</span>
              <span className="font-bold text-sky-700 font-mono-num">{totals.leaves.PL} ngày</span>
            </div>
            <div className="flex justify-between py-2.5">
              <span className="text-slate-600">Việc riêng (VR) — trừ chuyên cần</span>
              <span className="font-bold text-orange-700 font-mono-num">{totals.leaves.VR} ngày</span>
            </div>
            <div className="flex justify-between py-2.5">
              <span className="text-slate-600">Phép bệnh (PB) — trừ chuyên cần</span>
              <span className="font-bold text-purple-700 font-mono-num">{totals.leaves.PB} ngày</span>
            </div>
            <div className="flex justify-between py-2.5">
              <span className="text-slate-600">Nghỉ không phép (KP) — trừ chuyên cần</span>
              <span className="font-bold text-rose-700 font-mono-num">{totals.leaves.KP} ngày</span>
            </div>
            <div className="flex justify-between pt-3">
              <span className="font-bold text-slate-800">Trạng thái chuyên cần</span>
              <span
                className={`font-extrabold ${
                  totals.deductionLeaveDays > 0 ? 'text-rose-600' : 'text-emerald-600'
                }`}
              >
                {totals.deductionLeaveDays > 0
                  ? `Bị trừ chuyên cần (${totals.deductionLeaveDays} ngày nghỉ)`
                  : 'Đủ chuyên cần'}
              </span>
            </div>
          </div>
        </div>
      </div>

      {/* Financial Snapshot */}
      <div className="lg:col-span-5 bg-white rounded-2xl p-4 sm:p-5 border border-slate-200 space-y-3">
        <h3 className="text-sm font-bold text-slate-900">Tóm tắt thu nhập tháng {m}/{y}</h3>
        <div className="divide-y divide-slate-100 text-xs">
          <div className="flex justify-between py-2.5">
            <span className="text-slate-600">Tổng lương cơ bản & phụ cấp</span>
            <span className="font-bold text-slate-900 font-mono-num">
              {formatVndFull(payslip.tongLuong)} đ
            </span>
          </div>
          <div className="flex justify-between py-2.5">
            <span className="text-slate-600">Tổng tăng ca</span>
            <span className="font-bold text-slate-900 font-mono-num">
              {formatVndFull(payslip.tongTangCa)} đ
            </span>
          </div>
          <div className="flex justify-between py-2.5">
            <span className="text-slate-600">Khoản khác (tiền cơm, thưởng...)</span>
            <span className="font-bold text-slate-900 font-mono-num">
              {formatVndFull(payslip.tongKhoanKhac)} đ
            </span>
          </div>
          <div className="flex justify-between py-2.5">
            <span className="text-slate-600">Tổng thu nhập</span>
            <span className="font-bold text-slate-900 font-mono-num">
              {formatVndFull(payslip.tongThuNhap)} đ
            </span>
          </div>
          <div className="flex justify-between py-2.5">
            <span className="text-slate-600">Khấu trừ (BHXH, Công đoàn...)</span>
            <span className="font-bold text-rose-600 font-mono-num">
              -{formatVndFull(payslip.tongKhauTru)} đ
            </span>
          </div>
          <div className="flex justify-between py-3 bg-yellow-100 -mx-2 px-3 rounded-xl mt-2">
            <span className="font-extrabold text-slate-900">Thực lãnh dự kiến</span>
            <span className="font-extrabold text-slate-900 font-mono-num">
              {formatVndFull(payslip.thucLanh)} đ
            </span>
          </div>
        </div>
      </div>
    </div>
  );
};
