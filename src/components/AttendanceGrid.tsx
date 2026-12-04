import React, { useState } from 'react';
import { Calendar, ChevronLeft, ChevronRight, Download, HelpCircle, Moon, Sun, X } from 'lucide-react';
import { GridDataMap, LEAVE_CODES, LeaveCode, MonthTotals, WorkShift } from '../types';
import { formatViDate, pad2, todayStr } from '../utils/storage';
import { getVietnameseHolidayName, getVietnameseHolidaysForYear } from '../utils/vnHolidays';

type GridCol = 'work' | 'ot' | 'sun' | 'holiday';

interface AttendanceGridProps {
  currentMonth: string;
  gridData: GridDataMap;
  totals: MonthTotals;
  annualLeaveTotal: number;
  onUpdateCell: (dateKey: string, col: GridCol, value: string, shift?: WorkShift) => void;
  onUpdateShift: (dateKey: string, shift: WorkShift) => void;
  onSelectMonth: (ym: string) => void;
  onShiftMonth: (delta: number) => void;
  onToast: (msg: string) => void;
}

export const AttendanceGrid: React.FC<AttendanceGridProps> = ({
  currentMonth,
  gridData,
  totals,
  annualLeaveTotal,
  onUpdateCell,
  onUpdateShift,
  onSelectMonth,
  onShiftMonth,
  onToast,
}) => {
  const [editing, setEditing] = useState<{ dateKey: string; col: GridCol } | null>(null);
  const [customVal, setCustomVal] = useState('');
  const [modalShift, setModalShift] = useState<WorkShift>('day');
  const [showLegend, setShowLegend] = useState(false);
  const [holidayModalYear, setHolidayModalYear] = useState<number | null>(null);

  const [y, m] = currentMonth.split('-').map(Number);
  const daysInMonth = new Date(y, m, 0).getDate();
  const today = todayStr();
  const wdLabels = ['CN', 'T2', 'T3', 'T4', 'T5', 'T6', 'T7'];

  const monthStrip = Array.from({ length: 5 }, (_, idx) => {
    const dt = new Date(y, m - 1 + (idx - 2), 1);
    return {
      ym: `${dt.getFullYear()}-${pad2(dt.getMonth() + 1)}`,
      label: `${dt.getMonth() + 1}/${dt.getFullYear()}`,
    };
  });

  const openEditor = (dateKey: string, col: GridCol) => {
    const cell = gridData[dateKey] || { work: '', ot: '', sun: '', holiday: '' };
    const cur = cell[col] || '';
    if (col === 'work') {
      setCustomVal(cur && !LEAVE_CODES.includes(cur as LeaveCode) && cur !== '✓' ? cur : '');
    } else {
      setCustomVal(cur && cur !== '✓' ? cur : '');
    }
    setModalShift(cell.shift === 'night' ? 'night' : 'day');
    setEditing({ dateKey, col });
  };

  const handleSelectModalShift = (nextShift: WorkShift) => {
    setModalShift(nextShift);
    if (editing && gridData[editing.dateKey]) {
      onUpdateShift(editing.dateKey, nextShift);
    }
  };

  const applyValue = (val: string) => {
    if (!editing) return;
    const isLeave = editing.col === 'work' && LEAVE_CODES.includes(val as LeaveCode);
    onUpdateCell(editing.dateKey, editing.col, val, isLeave ? 'day' : modalShift);
    setEditing(null);
  };

  const handleCustomSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!editing) return;
    const trimmed = customVal.trim();
    if (trimmed === '') {
      applyValue('');
      return;
    }
    const num = Number(trimmed);
    if (Number.isNaN(num) || num < 0) {
      onToast('Vui lòng nhập số hợp lệ');
      return;
    }
    applyValue(String(Math.round(num * 100) / 100));
  };

  const handleExportCsv = () => {
    const headers = ['Ngay', 'Thu', 'Ca', 'NgayCong', 'TangCa', 'ChuNhat', 'LamLe'];
    const rows: string[] = [];
    for (let day = 1; day <= daysInMonth; day++) {
      const dateKey = `${y}-${pad2(m)}-${pad2(day)}`;
      const wdText = wdLabels[new Date(y, m - 1, day).getDay()];
      const c = gridData[dateKey] || { work: '', ot: '', sun: '', holiday: '' };
      const shiftLabel = c.shift === 'night' ? 'Ca dem' : 'Ca ngay';
      rows.push(
        [dateKey, wdText, shiftLabel, c.work || '', c.ot || '', c.sun || '', c.holiday || ''].join(',')
      );
    }
    const csvContent = '\uFEFF' + [headers.join(','), ...rows].join('\n');
    const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `bang-tich-${currentMonth}.csv`;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    onToast(`Đã tải bang-tich-${currentMonth}.csv`);
  };

  const annualLeft = Math.max(0, annualLeaveTotal - totals.leaves.PN);
  const colNames: Record<GridCol, string> = {
    work: 'Ngày công',
    ot: 'Tăng ca (giờ)',
    sun: 'Chủ nhật',
    holiday: 'Làm lễ',
  };
  const editingHolidayName = editing
    ? (() => {
        const [ey, em, ed] = editing.dateKey.split('-').map(Number);
        return getVietnameseHolidayName(ey, em, ed);
      })()
    : null;

  return (
    <div className="max-w-2xl mx-auto space-y-3">
      {/* Daily Vertical Grid */}
      <div className="rounded-2xl overflow-hidden border border-neutral-800 bg-neutral-900 shadow-sm">
        {/* Header Row */}
        <div className="grid grid-cols-[32px_34px_1fr_1fr_1fr_1fr] text-center text-[11px] sm:text-xs font-bold border-b border-neutral-700 bg-neutral-900 text-white">
          <div className="col-span-2 py-2.5 px-1 text-emerald-400 font-mono-num border-r border-neutral-700 flex items-center justify-center">
            {pad2(m)}.{y}
          </div>
          <div className="py-2.5 px-1 text-yellow-200 border-r border-neutral-700 flex items-center justify-center leading-tight">
            Ngày công
          </div>
          <div className="py-2.5 px-1 text-lime-200 border-r border-neutral-700 flex items-center justify-center leading-tight">
            Tăng ca
          </div>
          <div className="py-2.5 px-1 text-cyan-200 border-r border-neutral-700 flex items-center justify-center leading-tight">
            Chủ nhật
          </div>
          <div className="py-2.5 px-1 text-violet-200 flex items-center justify-center leading-tight">
            Làm lễ
          </div>
        </div>

        {/* Summary Row */}
        <div className="grid grid-cols-[32px_34px_1fr_1fr_1fr_1fr] text-center text-xs font-extrabold border-b-2 border-neutral-700">
          <div className="col-span-2 py-2.5 bg-white text-neutral-900 border-r border-neutral-400 flex items-center justify-center">
            Tổng
          </div>
          <div className="py-2.5 bg-yellow-200 text-neutral-900 border-r border-neutral-400 font-mono-num">
            {totals.sumWork}
          </div>
          <div className="py-2.5 bg-lime-200 text-neutral-900 border-r border-neutral-400 font-mono-num">
            {totals.sumOt}
          </div>
          <div className="py-2.5 bg-cyan-200 text-neutral-900 border-r border-neutral-400 font-mono-num">
            {totals.sumSun}
          </div>
          <div className="py-2.5 bg-violet-200 text-neutral-900 font-mono-num">
            {totals.sumHoliday}
          </div>
        </div>

        {/* 1..31 Days Rows */}
        <div className="divide-y divide-neutral-400/70">
          {Array.from({ length: daysInMonth }, (_, i) => {
            const day = i + 1;
            const dateKey = `${y}-${pad2(m)}-${pad2(day)}`;
            const dt = new Date(y, m - 1, day);
            const wdIdx = dt.getDay();
            const wdText = wdLabels[wdIdx];
            const isWeekend = wdIdx === 0 || wdIdx === 6;
            const isToday = dateKey === today;
            const isPayday = day === 10;
            const holidayName = getVietnameseHolidayName(y, m, day);
            const isHoliday = Boolean(holidayName);

            const cell = gridData[dateKey] || { work: '', ot: '', sun: '', holiday: '' };
            const wv = cell.work || '';
            const isNight = cell.shift === 'night';
            const isLeave = LEAVE_CODES.includes(wv as LeaveCode);

            let workBg = isNight
              ? 'bg-indigo-900 hover:bg-indigo-800 text-amber-200'
              : 'bg-yellow-200 hover:bg-yellow-300 text-neutral-900';
            if (wv === 'PN' || wv === 'PL') {
              workBg = 'bg-blue-100 hover:bg-blue-200 text-blue-900';
            } else if (wv === 'VR' || wv === 'PB') {
              workBg = 'bg-orange-100 hover:bg-orange-200 text-orange-900';
            } else if (wv === 'KP') {
              workBg = 'bg-rose-100 hover:bg-rose-200 text-rose-800';
            }

            const otBg = isNight
              ? cell.ot
                ? 'bg-indigo-800 hover:bg-indigo-700 text-lime-200'
                : 'bg-indigo-100 hover:bg-indigo-200 text-indigo-900'
              : 'bg-lime-200 hover:bg-lime-300 active:bg-lime-400 text-neutral-900';

            const sunBg = isNight
              ? cell.sun
                ? 'bg-indigo-800 hover:bg-indigo-700 text-cyan-200'
                : 'bg-indigo-100 hover:bg-indigo-200 text-indigo-900'
              : 'bg-cyan-200 hover:bg-cyan-300 active:bg-cyan-400 text-neutral-900';

            const holidayBg = isNight
              ? cell.holiday
                ? 'bg-indigo-800 hover:bg-indigo-700 text-violet-200'
                : 'bg-indigo-100 hover:bg-indigo-200 text-indigo-900'
              : 'bg-violet-200 hover:bg-violet-300 active:bg-violet-400 text-neutral-900';

            const dayBg = isHoliday
              ? isToday
                ? 'bg-rose-50 text-rose-600 font-extrabold ring-2 ring-inset ring-emerald-500'
                : 'bg-rose-50 text-rose-600 font-extrabold'
              : isToday
                ? isPayday
                  ? 'bg-emerald-600 text-yellow-200 font-extrabold ring-1 ring-inset ring-yellow-300'
                  : 'bg-emerald-600 text-white font-extrabold'
                : isPayday
                  ? 'bg-neutral-700 text-yellow-300 font-extrabold'
                  : 'bg-neutral-700 text-white font-semibold';

            const dayTitle = [
              holidayName ? `Nghỉ lễ hưởng lương: ${holidayName}` : '',
              isPayday ? 'Ngày 10: Nhận lương' : '',
            ]
              .filter(Boolean)
              .join(' · ');

            return (
              <div
                key={dateKey}
                className="grid grid-cols-[32px_34px_1fr_1fr_1fr_1fr] text-center text-xs min-h-[34px] select-none"
              >
                <div
                  title={dayTitle || undefined}
                  className={`${dayBg} border-r border-neutral-400/70 flex items-center justify-center font-mono-num`}
                >
                  {day}
                </div>
                <div
                  title={holidayName || undefined}
                  className={`${isHoliday ? 'bg-rose-50 text-rose-600 font-extrabold' : `bg-white ${isWeekend ? 'text-rose-600 font-bold' : 'text-neutral-900 font-medium'}`} border-r border-neutral-400/70 flex items-center justify-center`}
                >
                  {wdText}
                </div>
                <button
                  type="button"
                  onClick={() => openEditor(dateKey, 'work')}
                  aria-label={`Ngày công ${dateKey}`}
                  className={`${workBg} font-bold border-r border-neutral-400/70 flex items-center justify-center gap-0.5 font-mono-num transition-colors focus-visible:outline-2 focus-visible:outline-indigo-600`}
                >
                  <span>{wv}</span>
                  {isNight && !isLeave && wv && (
                    <Moon className="w-2.5 h-2.5 text-amber-300 shrink-0" />
                  )}
                </button>
                <button
                  type="button"
                  onClick={() => openEditor(dateKey, 'ot')}
                  aria-label={`Tăng ca ${dateKey}`}
                  className={`${otBg} font-bold border-r border-neutral-400/70 flex items-center justify-center gap-0.5 font-mono-num transition-colors focus-visible:outline-2 focus-visible:outline-indigo-600`}
                >
                  <span>{cell.ot || ''}</span>
                  {isNight && cell.ot && <Moon className="w-2.5 h-2.5 opacity-80 shrink-0" />}
                </button>
                <button
                  type="button"
                  onClick={() => openEditor(dateKey, 'sun')}
                  aria-label={`Chủ nhật ${dateKey}`}
                  className={`${sunBg} font-bold border-r border-neutral-400/70 flex items-center justify-center gap-0.5 font-mono-num transition-colors focus-visible:outline-2 focus-visible:outline-indigo-600`}
                >
                  <span>{cell.sun || ''}</span>
                  {isNight && cell.sun && <Moon className="w-2.5 h-2.5 opacity-80 shrink-0" />}
                </button>
                <button
                  type="button"
                  onClick={() => openEditor(dateKey, 'holiday')}
                  aria-label={`Làm lễ ${dateKey}`}
                  className={`${holidayBg} font-bold flex items-center justify-center gap-0.5 font-mono-num transition-colors focus-visible:outline-2 focus-visible:outline-indigo-600`}
                >
                  <span>{cell.holiday || ''}</span>
                  {isNight && cell.holiday && <Moon className="w-2.5 h-2.5 opacity-80 shrink-0" />}
                </button>
              </div>
            );
          })}
        </div>
      </div>

      {/* Bottom Month Strip, Optional Legend Trigger & CSV Export */}
      <div className="flex flex-wrap items-center justify-between gap-2 bg-neutral-900 rounded-2xl px-2.5 py-2 text-xs">
        <div className="flex items-center gap-1 overflow-x-auto no-scrollbar">
          <button
            type="button"
            onClick={() => onShiftMonth(-1)}
            aria-label="Tháng trước"
            className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-xl text-neutral-300 hover:text-white hover:bg-neutral-800 transition-colors shrink-0"
          >
            <ChevronLeft className="w-4 h-4" />
          </button>
          {monthStrip.map((item) => {
            const active = item.ym === currentMonth;
            return (
              <button
                key={item.ym}
                type="button"
                onClick={() => onSelectMonth(item.ym)}
                className={`px-3 min-h-[36px] rounded-xl text-xs font-semibold font-mono-num shrink-0 whitespace-nowrap transition-colors ${
                  active
                    ? 'border border-emerald-400 text-emerald-400 bg-emerald-500/10'
                    : 'text-neutral-300 hover:text-white hover:bg-neutral-800'
                }`}
              >
                {item.label}
              </button>
            );
          })}
          <button
            type="button"
            onClick={() => onShiftMonth(1)}
            aria-label="Tháng sau"
            className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-xl text-neutral-300 hover:text-white hover:bg-neutral-800 transition-colors shrink-0"
          >
            <ChevronRight className="w-4 h-4" />
          </button>
        </div>

        <div className="flex items-center gap-1.5 shrink-0 ml-auto">
          <button
            type="button"
            onClick={() => setHolidayModalYear(y)}
            className="px-3 min-h-[36px] rounded-xl bg-neutral-800 hover:bg-neutral-700 text-rose-300 font-semibold text-xs shrink-0 whitespace-nowrap inline-flex items-center gap-1.5 transition-colors"
          >
            <Calendar className="w-3.5 h-3.5" />
            <span>Ngày lễ</span>
          </button>
          <button
            type="button"
            onClick={() => setShowLegend(true)}
            className="px-3 min-h-[36px] rounded-xl bg-neutral-800 hover:bg-neutral-700 text-neutral-200 font-semibold text-xs shrink-0 whitespace-nowrap inline-flex items-center gap-1.5 transition-colors"
          >
            <HelpCircle className="w-3.5 h-3.5" />
            <span>Chú thích</span>
          </button>
          <button
            type="button"
            onClick={handleExportCsv}
            className="px-3 min-h-[36px] rounded-xl bg-neutral-800 hover:bg-neutral-700 text-emerald-400 font-semibold text-xs shrink-0 whitespace-nowrap inline-flex items-center gap-1.5 transition-colors"
          >
            <Download className="w-3.5 h-3.5" />
            <span>Xuất CSV</span>
          </button>
        </div>
      </div>

      {/* Vietnamese Statutory Holidays List Modal */}
      {holidayModalYear !== null && (() => {
        const holidayList = getVietnameseHolidaysForYear(holidayModalYear);
        return (
          <div
            className="fixed inset-0 z-50 bg-slate-900/50 backdrop-blur-xs flex items-center justify-center p-4"
            onClick={() => setHolidayModalYear(null)}
          >
            <div
              className="bg-white w-full max-w-md rounded-2xl p-5 space-y-3.5 shadow-2xl border border-slate-200 max-h-[85vh] flex flex-col"
              onClick={(e) => e.stopPropagation()}
            >
              <div className="flex items-center justify-between gap-2">
                <div>
                  <h3 className="text-sm font-bold text-slate-900">
                    Ngày lễ Việt Nam được nghỉ hưởng lương
                  </h3>
                  <p className="text-[11px] text-slate-500 mt-0.5 font-mono-num">
                    Tổng cộng {holidayList.length} ngày trong năm {holidayModalYear}
                  </p>
                </div>
                <button
                  type="button"
                  onClick={() => setHolidayModalYear(null)}
                  aria-label="Đóng"
                  className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-lg text-slate-400 hover:bg-slate-100 hover:text-slate-700"
                >
                  <X className="w-4 h-4" />
                </button>
              </div>

              <div className="flex items-center justify-between bg-slate-50 border border-slate-200 rounded-xl px-2 py-1.5">
                <button
                  type="button"
                  onClick={() => setHolidayModalYear((prev) => (prev ?? y) - 1)}
                  aria-label="Năm trước"
                  className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-lg hover:bg-slate-200 text-slate-700"
                >
                  <ChevronLeft className="w-4 h-4" />
                </button>
                <span className="text-xs font-extrabold text-slate-900 font-mono-num">
                  Năm {holidayModalYear}
                </span>
                <button
                  type="button"
                  onClick={() => setHolidayModalYear((prev) => (prev ?? y) + 1)}
                  aria-label="Năm sau"
                  className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-lg hover:bg-slate-200 text-slate-700"
                >
                  <ChevronRight className="w-4 h-4" />
                </button>
              </div>

              <div className="overflow-y-auto divide-y divide-slate-100 pr-1 -mr-1">
                {holidayList.map((item) => (
                  <button
                    key={item.dateKey}
                    type="button"
                    onClick={() => {
                      onSelectMonth(`${item.year}-${pad2(item.month)}`);
                      setHolidayModalYear(null);
                    }}
                    className="w-full py-2.5 px-2 text-left flex items-center justify-between gap-3 hover:bg-rose-50/70 rounded-lg transition-colors"
                  >
                    <span className="font-mono-num text-xs font-extrabold text-rose-600 bg-rose-50 border border-rose-200 px-2 py-1 rounded-lg shrink-0">
                      {pad2(item.day)}/{pad2(item.month)} ({item.weekday})
                    </span>
                    <span className="text-xs font-medium text-slate-800 flex-1 leading-snug">
                      {item.name}
                    </span>
                  </button>
                ))}
              </div>

              <button
                type="button"
                onClick={() => setHolidayModalYear(null)}
                className="w-full min-h-[44px] rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-bold shrink-0"
              >
                Đóng danh sách
              </button>
            </div>
          </div>
        );
      })()}

      {/* Optional Legend Modal */}
      {showLegend && (
        <div
          className="fixed inset-0 z-50 bg-slate-900/50 backdrop-blur-xs flex items-center justify-center p-4"
          onClick={() => setShowLegend(false)}
        >
          <div
            className="bg-white w-full max-w-sm rounded-2xl p-5 space-y-4 shadow-2xl border border-slate-200"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between">
              <h3 className="text-sm font-bold text-slate-900">Chú thích bảng chấm công</h3>
              <button
                type="button"
                onClick={() => setShowLegend(false)}
                aria-label="Đóng"
                className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-lg text-slate-400 hover:bg-slate-100 hover:text-slate-700"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <div className="divide-y divide-slate-100 text-xs">
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-bold text-blue-800 bg-blue-100 px-2 py-0.5 rounded">PN</span>
                <span className="text-slate-700 flex-1">Phép năm — Hưởng lương, không trừ chuyên cần</span>
              </div>
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-bold text-sky-800 bg-sky-100 px-2 py-0.5 rounded">PL</span>
                <span className="text-slate-700 flex-1">Nghỉ lễ — Hưởng lương, không trừ chuyên cần</span>
              </div>
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-bold text-orange-800 bg-orange-100 px-2 py-0.5 rounded">VR</span>
                <span className="text-slate-700 flex-1">Việc riêng — Bị trừ chuyên cần</span>
              </div>
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-bold text-purple-800 bg-purple-100 px-2 py-0.5 rounded">PB</span>
                <span className="text-slate-700 flex-1">Phép bệnh — Bị trừ chuyên cần</span>
              </div>
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-bold text-rose-800 bg-rose-100 px-2 py-0.5 rounded">KP</span>
                <span className="text-slate-700 flex-1">Không phép — Bị trừ chuyên cần</span>
              </div>
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-bold text-neutral-900 bg-yellow-200 px-2 py-0.5 rounded inline-flex items-center gap-1">
                  <Sun className="w-3 h-3" /> Ca ngày
                </span>
                <span className="text-slate-700 flex-1">
                  Ô màu vàng sáng — Tăng ca 150% / CN 200% / Lễ 300%
                </span>
              </div>
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-bold text-amber-200 bg-indigo-900 px-2 py-0.5 rounded inline-flex items-center gap-1">
                  <Moon className="w-3 h-3 text-amber-300" /> Ca đêm
                </span>
                <span className="text-slate-700 flex-1">
                  Ô màu xanh tím đậm — Tự cộng phụ cấp đêm 30% & đồng bộ tăng ca 210% / CN 270% / Lễ 400%
                </span>
              </div>
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-bold text-violet-900 bg-violet-200 px-2 py-0.5 rounded">Làm lễ</span>
                <span className="text-slate-700 flex-1">Giờ/ngày đi làm ngày Lễ (tính 300% / 400%)</span>
              </div>
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-extrabold text-rose-600 bg-rose-50 border border-rose-200 px-2 py-0.5 rounded font-mono-num">
                  1/1 · Lễ
                </span>
                <span className="text-slate-700 flex-1">
                  Chữ đỏ: Ngày lễ Việt Nam được nghỉ hưởng lương (1/1, Tết ÂL, Giỗ Tổ 10/3 ÂL, 30/4, 1/5, 27/7 từ 2027, Quốc khánh 2/9, Văn hóa VN 24/11 từ 2026 & nghỉ bù CN)
                </span>
              </div>
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-extrabold text-yellow-300 bg-neutral-700 px-2 py-0.5 rounded font-mono-num">10</span>
                <span className="text-slate-700 flex-1">Ngày 10 hàng tháng: Ngày nhận lương</span>
              </div>
              <div className="py-2 flex items-center justify-between gap-3">
                <span className="font-extrabold text-white bg-emerald-600 px-2 py-0.5 rounded">Hôm nay</span>
                <span className="text-slate-700 flex-1">Ô ngày hiện tại được tô xanh lá</span>
              </div>
            </div>

            <button
              type="button"
              onClick={() => setShowLegend(false)}
              className="w-full min-h-[44px] rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-bold"
            >
              Đóng chú thích
            </button>
          </div>
        </div>
      )}

      {/* Modal Input for Grid Cell */}
      {editing && (
        <div
          className="fixed inset-0 z-50 bg-slate-900/50 backdrop-blur-xs flex items-center justify-center p-4"
          onClick={() => setEditing(null)}
        >
          <div
            className="bg-white w-full max-w-xs rounded-2xl p-4 space-y-3 shadow-2xl border border-slate-200"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between">
              <h3 className="text-sm font-bold text-slate-900">
                {colNames[editing.col]} · {formatViDate(editing.dateKey)}
              </h3>
              <button
                type="button"
                onClick={() => setEditing(null)}
                aria-label="Đóng"
                className="min-w-[36px] min-h-[36px] flex items-center justify-center rounded-lg text-slate-400 hover:bg-slate-100 hover:text-slate-700"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            {editingHolidayName && (
              <div className="text-xs font-bold text-rose-600 bg-rose-50 border border-rose-200 rounded-xl px-3 py-2">
                Ngày lễ: {editingHolidayName} (nghỉ hưởng lương)
              </div>
            )}

            {/* Chọn Ca ngày / Ca đêm cho ngày đang chấm */}
            <div className="space-y-1.5">
              <div className="grid grid-cols-2 gap-1.5">
                <button
                  type="button"
                  onClick={() => handleSelectModalShift('day')}
                  className={`min-h-[40px] rounded-xl text-xs font-bold border inline-flex items-center justify-center gap-1.5 transition-colors ${
                    modalShift === 'day'
                      ? 'bg-yellow-200 border-amber-400 text-neutral-900 shadow-xs'
                      : 'bg-slate-50 border-slate-200 text-slate-600 hover:bg-slate-100'
                  }`}
                >
                  <Sun className="w-3.5 h-3.5" />
                  <span>Ca ngày</span>
                </button>
                <button
                  type="button"
                  onClick={() => handleSelectModalShift('night')}
                  className={`min-h-[40px] rounded-xl text-xs font-bold border inline-flex items-center justify-center gap-1.5 transition-colors ${
                    modalShift === 'night'
                      ? 'bg-indigo-900 border-indigo-950 text-amber-200 shadow-xs'
                      : 'bg-slate-50 border-slate-200 text-slate-600 hover:bg-slate-100'
                  }`}
                >
                  <Moon className="w-3.5 h-3.5" />
                  <span>Ca đêm</span>
                </button>
              </div>
              {modalShift === 'night' && (
                <div className="text-[11px] font-medium text-indigo-950 bg-indigo-50 border border-indigo-200 rounded-lg px-2.5 py-1.5 leading-snug">
                  Ca đêm: tự cộng phụ cấp đêm 30% & đồng bộ tăng ca đêm (210% / 270% / 400%).
                </div>
              )}
            </div>

            {editing.col === 'work' ? (
              <div className="space-y-2.5">
                <div className="grid grid-cols-3 gap-2">
                  <button
                    type="button"
                    onClick={() => applyValue('0.5')}
                    className="min-h-[44px] rounded-xl bg-amber-50 hover:bg-amber-100 border border-amber-200 text-amber-900 text-sm font-extrabold"
                  >
                    0.5 công
                  </button>
                  <button
                    type="button"
                    onClick={() => applyValue('1')}
                    className="min-h-[44px] rounded-xl bg-emerald-50 hover:bg-emerald-100 border border-emerald-200 text-emerald-900 text-sm font-extrabold"
                  >
                    1 công
                  </button>
                  <button
                    type="button"
                    onClick={() => applyValue('')}
                    className="min-h-[44px] rounded-xl bg-rose-50 hover:bg-rose-100 border border-rose-200 text-rose-700 text-xs font-bold"
                  >
                    Xóa
                  </button>
                </div>

                <div className="flex items-center justify-between pt-1 text-[11px]">
                  <span className="font-semibold text-slate-500">Nghỉ phép</span>
                  <span className="font-bold text-blue-700 font-mono-num">
                    Còn {annualLeft}/{annualLeaveTotal} ngày PN
                  </span>
                </div>

                <div className="text-[11px] font-medium text-emerald-800 bg-emerald-50 border border-emerald-200 rounded-lg px-2.5 py-1.5">
                  Hưởng lương & không trừ chuyên cần
                </div>
                <div className="grid grid-cols-2 gap-1.5">
                  <button
                    type="button"
                    onClick={() => applyValue('PN')}
                    className="min-h-[44px] px-2 rounded-xl bg-blue-50 hover:bg-blue-100 border border-blue-200 text-blue-800 text-xs font-bold"
                  >
                    PN · Phép năm
                  </button>
                  <button
                    type="button"
                    onClick={() => applyValue('PL')}
                    className="min-h-[44px] px-2 rounded-xl bg-sky-50 hover:bg-sky-100 border border-sky-200 text-sky-800 text-xs font-bold"
                  >
                    PL · Nghỉ lễ
                  </button>
                </div>

                <div className="text-[11px] font-medium text-rose-800 bg-rose-50 border border-rose-200 rounded-lg px-2.5 py-1.5">
                  Các phép khác (bị trừ chuyên cần)
                </div>
                <div className="grid grid-cols-2 gap-1.5">
                  <button
                    type="button"
                    onClick={() => applyValue('VR')}
                    className="min-h-[44px] px-2 rounded-xl bg-orange-50 hover:bg-orange-100 border border-orange-200 text-orange-800 text-xs font-bold"
                  >
                    VR · Việc riêng
                  </button>
                  <button
                    type="button"
                    onClick={() => applyValue('PB')}
                    className="min-h-[44px] px-2 rounded-xl bg-purple-50 hover:bg-purple-100 border border-purple-200 text-purple-800 text-xs font-bold"
                  >
                    PB · Phép bệnh
                  </button>
                  <button
                    type="button"
                    onClick={() => applyValue('KP')}
                    className="col-span-2 min-h-[44px] px-2 rounded-xl bg-rose-50 hover:bg-rose-100 border border-rose-200 text-rose-800 text-xs font-bold"
                  >
                    KP · Nghỉ không phép
                  </button>
                </div>

                <form onSubmit={handleCustomSubmit} className="flex gap-2 pt-2 border-t border-slate-100">
                  <input
                    type="number"
                    step="0.05"
                    min="0"
                    max="2"
                    value={customVal}
                    onChange={(e) => setCustomVal(e.target.value)}
                    placeholder="Số công tùy chọn (0.75)..."
                    className="flex-1 text-xs border border-slate-200 rounded-xl px-3 py-2 font-mono-num focus:outline-none focus:ring-2 focus:ring-slate-900"
                  />
                  <button
                    type="submit"
                    className="px-4 min-h-[40px] rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-bold"
                  >
                    Lưu
                  </button>
                </form>
              </div>
            ) : (
              <div className="space-y-3">
                <div className="grid grid-cols-4 gap-1.5">
                  {['0.5', '1', '1.5', '2', '3', '4', '8'].map((val) => (
                    <button
                      key={val}
                      type="button"
                      onClick={() => applyValue(val)}
                      className="min-h-[44px] rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-800 text-xs font-bold font-mono-num"
                    >
                      {val}
                    </button>
                  ))}
                  <button
                    type="button"
                    onClick={() => applyValue('')}
                    className="min-h-[44px] rounded-xl bg-rose-50 hover:bg-rose-100 text-rose-700 text-xs font-bold"
                  >
                    Xóa
                  </button>
                </div>
                <form onSubmit={handleCustomSubmit} className="flex gap-2">
                  <input
                    type="number"
                    step="0.1"
                    min="0"
                    max="24"
                    autoFocus
                    value={customVal}
                    onChange={(e) => setCustomVal(e.target.value)}
                    placeholder="Nhập số giờ..."
                    className="flex-1 text-sm border border-slate-200 rounded-xl px-3 py-2 font-mono-num focus:outline-none focus:ring-2 focus:ring-slate-900"
                  />
                  <button
                    type="submit"
                    className="px-4 min-h-[44px] rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-bold"
                  >
                    Lưu
                  </button>
                </form>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
