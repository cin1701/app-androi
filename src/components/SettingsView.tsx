import React, { useEffect, useState } from 'react';
import {
  Bell,
  ChevronDown,
  CircleDollarSign,
  Copy,
  Database,
  Download,
  Mail,
  Smartphone,
  Upload,
} from 'lucide-react';
import { AppState, MonthTotals, OtRateKey, SalaryConfig } from '../types';
import { OT_RATE_TIERS, PayslipCalculationResult, formatVndFull } from '../utils/salary';
import { pad2, todayStr } from '../utils/storage';
import { PWAInstallButton } from './PWAInstallButton';

export type SettingsSectionId = 'salary' | 'backup' | 'reminder' | 'app';
type SalarySubId = 'mode' | 'ot' | 'income' | 'deduction' | 'preview';
type BackupSubId = 'json' | 'gmail' | 'leave';
type ReminderSubId = 'schedule' | 'test';
type OtPickerId =
  | 'otTargetKey'
  | 'sundayTargetKey'
  | 'holidayTargetKey'
  | 'nightOtTargetKey'
  | 'nightSundayTargetKey'
  | 'nightHolidayTargetKey';

interface SettingsViewProps {
  state: AppState;
  totals: MonthTotals;
  payslip: PayslipCalculationResult;
  initialOpenSection?: SettingsSectionId | null;
  onUpdateSettings: (patch: Partial<AppState['settings']>) => void;
  onUpdateSalaryConfig: (patch: Partial<SalaryConfig>) => void;
  onOpenPayslip: () => void;
  onImportState: (imported: Partial<AppState>) => void;
  onToast: (msg: string) => void;
  onTestReminder: () => void;
}

export const SettingsView: React.FC<SettingsViewProps> = ({
  state,
  totals,
  payslip,
  initialOpenSection = null,
  onUpdateSettings,
  onUpdateSalaryConfig,
  onOpenPayslip,
  onImportState,
  onToast,
  onTestReminder,
}) => {
  const [openSection, setOpenSection] = useState<SettingsSectionId | null>(initialOpenSection);
  const [openSalarySub, setOpenSalarySub] = useState<SalarySubId | null>(null);
  const [openOtPicker, setOpenOtPicker] = useState<OtPickerId | null>(null);
  const [openBackupSub, setOpenBackupSub] = useState<BackupSubId | null>(null);
  const [openReminderSub, setOpenReminderSub] = useState<ReminderSubId | null>(null);
  const [confirmImport, setConfirmImport] = useState<Partial<AppState> | null>(null);

  useEffect(() => {
    setOpenSection(initialOpenSection);
  }, [initialOpenSection]);

  const toggleSection = (id: SettingsSectionId) => {
    setOpenSection((prev) => (prev === id ? null : id));
  };

  const toggleSalarySub = (id: SalarySubId) => {
    setOpenSalarySub((prev) => (prev === id ? null : id));
  };

  const toggleBackupSub = (id: BackupSubId) => {
    setOpenBackupSub((prev) => (prev === id ? null : id));
  };

  const toggleReminderSub = (id: ReminderSubId) => {
    setOpenReminderSub((prev) => (prev === id ? null : id));
  };

  const countDays = Object.keys(state.gridData || {}).length;
  const notificationPermission =
    typeof window !== 'undefined' && 'Notification' in window
      ? Notification.permission
      : 'unsupported';

  const handleIntConfig = (field: keyof SalaryConfig, raw: string) => {
    const digits = raw.replace(/\D/g, '');
    const val = digits === '' ? 0 : Number(digits);
    if (!Number.isNaN(val)) {
      onUpdateSalaryConfig({ [field]: val } as Partial<SalaryConfig>);
    }
  };

  const buildBackupPayload = () =>
    JSON.stringify(
      {
        app: 'cham_cong_doc',
        version: 3,
        exportedAt: new Date().toISOString(),
        settings: state.settings,
        salaryConfig: state.salaryConfig,
        monthlyPayslips: state.monthlyPayslips,
        gridData: state.gridData,
      },
      null,
      2
    );

  const buildGmailBodyText = () =>
    [
      `Sao lưu bảng chấm công tháng ${state.currentMonth}`,
      `- Ngày công: ${totals.sumWork} (Ngày: ${totals.dayWorkDays}, Đêm: ${totals.nightWorkDays})`,
      `- Tăng ca: ${totals.sumOt} (Ngày: ${totals.dayOtHours}, Đêm: ${totals.nightOtHours})`,
      `- Chủ nhật: ${totals.sumSun}`,
      `- Làm lễ: ${totals.sumHoliday}`,
      `- Phép năm: ${totals.leaves.PN} | Phép lễ: ${totals.leaves.PL} | Việc riêng: ${totals.leaves.VR} | Bệnh: ${totals.leaves.PB} | Không phép: ${totals.leaves.KP}`,
      '',
      '--- DỮ LIỆU KHÔI PHỤC (JSON) ---',
      buildBackupPayload(),
    ].join('\n');

  const handleExportJson = () => {
    const payload = buildBackupPayload();
    const blob = new Blob([payload], { type: 'application/json;charset=utf-8;' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `cham-cong-backup-${todayStr()}.json`;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    onToast('Đã xuất file dữ liệu JSON');
  };

  const handleImportFile = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      try {
        const parsed = JSON.parse(String(reader.result || '{}'));
        if (!parsed || typeof parsed.gridData !== 'object') {
          onToast('File không đúng định dạng sao lưu');
          return;
        }
        setConfirmImport(parsed);
      } catch {
        onToast('Không thể đọc file JSON');
      }
    };
    reader.readAsText(file);
    e.target.value = '';
  };

  const handleCopyBackup = () => {
    const text = buildGmailBodyText();
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard
        .writeText(text)
        .then(() => onToast('Đã sao chép nội dung sao lưu'))
        .catch(() => onToast('Không thể sao chép tự động'));
    } else {
      onToast('Trình duyệt không hỗ trợ sao chép');
    }
  };

  const gmailHref = (() => {
    const to = (state.settings.gmailEmail || '').trim();
    const subject = `Sao lưu chấm công tháng ${state.currentMonth} (${todayStr()})`;
    const body = buildGmailBodyText();
    return `https://mail.google.com/mail/?view=cm&fs=1&to=${encodeURIComponent(to)}&su=${encodeURIComponent(subject)}&body=${encodeURIComponent(body)}`;
  })();

  const handleMarkGmailBackup = () => {
    const now = new Date();
    const stamp = `${pad2(now.getHours())}:${pad2(now.getMinutes())} ${pad2(now.getDate())}/${pad2(now.getMonth() + 1)}/${now.getFullYear()}`;
    onUpdateSettings({ lastGmailBackup: stamp });
    onToast('Đang mở Gmail để gửi sao lưu');
  };

  const permissionHint =
    notificationPermission === 'granted'
      ? 'Trình duyệt đã cho phép thông báo'
      : notificationPermission === 'denied'
        ? 'Thông báo trình duyệt đang bị chặn — vẫn nhắc trong ứng dụng'
        : notificationPermission === 'unsupported'
          ? 'Thiết bị sẽ nhận nhắc nhở trực tiếp trong ứng dụng'
          : 'Bấm "Gửi thông báo thử ngay" để cấp quyền thông báo trên máy';

  const { salaryConfig } = state;
  const [y, m] = state.currentMonth.split('-');
  const effectiveInsuranceBase = salaryConfig.insuranceUseBaseSalary
    ? salaryConfig.luongCb
    : salaryConfig.insuranceBase;

  const getTierPercent = (key: OtRateKey) =>
    OT_RATE_TIERS.find((t) => t.key === key)?.percent ?? 150;

  const totalAllowance =
    salaryConfig.hieuSuat +
    salaryConfig.chuyenCan +
    salaryConfig.hoTroDiLai +
    salaryConfig.hoTroNhaO +
    salaryConfig.phuCapKyNang +
    salaryConfig.phuCapCv +
    salaryConfig.phuCapTrachNhiem +
    salaryConfig.troCapSinhHoat +
    salaryConfig.lienLac +
    salaryConfig.thamNien;

  const renderOtPickerItem = (id: OtPickerId, title: string, accent: 'day' | 'night') => {
    const currentKey = salaryConfig[id];
    const isOpen = openOtPicker === id;
    const activeClass =
      accent === 'night'
        ? 'bg-indigo-900 text-amber-200 border-indigo-950'
        : 'bg-slate-900 text-white border-slate-900';

    return (
      <div
        key={id}
        className={`rounded-xl border overflow-hidden ${
          accent === 'night' ? 'border-indigo-200 bg-indigo-50/40' : 'border-slate-200 bg-white'
        }`}
      >
        <button
          type="button"
          onClick={() => setOpenOtPicker((prev) => (prev === id ? null : id))}
          aria-expanded={isOpen}
          className="w-full min-h-[42px] px-3 py-2 flex items-center justify-between gap-2 text-left hover:bg-slate-50/80 transition-colors"
        >
          <span
            className={`text-xs font-semibold ${
              accent === 'night' ? 'text-indigo-950' : 'text-slate-800'
            }`}
          >
            {title}
          </span>
          <span className="inline-flex items-center gap-1.5 shrink-0">
            <span
              className={`font-mono-num text-xs font-extrabold px-2 py-0.5 rounded-lg ${
                accent === 'night'
                  ? 'bg-indigo-900 text-amber-200'
                  : 'bg-slate-100 text-slate-900'
              }`}
            >
              {getTierPercent(currentKey)}%
            </span>
            <ChevronDown
              className={`w-4 h-4 text-slate-400 transition-transform ${
                isOpen ? 'rotate-180 text-slate-700' : ''
              }`}
            />
          </span>
        </button>

        {isOpen && (
          <div className="px-3 pb-3 pt-2 border-t border-slate-200/70 grid grid-cols-4 gap-1.5">
            {OT_RATE_TIERS.map((tier) => {
              const selected = currentKey === tier.key;
              return (
                <button
                  key={tier.key}
                  type="button"
                  onClick={() => {
                    onUpdateSalaryConfig({ [id]: tier.key } as Partial<SalaryConfig>);
                    setOpenOtPicker(null);
                  }}
                  className={`min-h-[38px] rounded-xl font-mono-num text-xs font-bold border transition-colors ${
                    selected
                      ? activeClass
                      : 'bg-white border-slate-200 text-slate-700 hover:bg-slate-100'
                  }`}
                >
                  {tier.percent}%
                </button>
              );
            })}
          </div>
        )}
      </div>
    );
  };

  return (
    <div className="max-w-3xl mx-auto space-y-3">
      {/* MỤC 1: MỨC LƯƠNG & CÁCH TÍNH TỰ ĐỘNG */}
      <section className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
        <button
          type="button"
          onClick={() => toggleSection('salary')}
          aria-expanded={openSection === 'salary'}
          className="w-full p-4 sm:p-5 flex items-center justify-between gap-3 text-left hover:bg-slate-50 transition-colors"
        >
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-10 h-10 rounded-xl bg-amber-100 text-amber-800 flex items-center justify-center shrink-0">
              <CircleDollarSign className="w-5 h-5" />
            </div>
            <div className="min-w-0">
              <h2 className="text-sm sm:text-base font-bold text-slate-900">
                Mức lương & Cách tính tự động
              </h2>
              <p className="text-xs text-slate-500 mt-0.5 font-mono-num truncate">
                Lương CB: {formatVndFull(salaryConfig.luongCb)} đ · Thực lãnh {m}/{y}:{' '}
                {formatVndFull(payslip.thucLanh)} đ
              </p>
            </div>
          </div>
          <ChevronDown
            className={`w-5 h-5 text-slate-400 shrink-0 transition-transform duration-200 ${
              openSection === 'salary' ? 'rotate-180 text-slate-800' : ''
            }`}
          />
        </button>

        {openSection === 'salary' && (
          <div className="px-3.5 sm:px-5 pb-4 pt-2 border-t border-slate-100 space-y-2 text-xs">
            {/* Sub-item 1: Cách tính công & giờ chuẩn */}
            <div className="rounded-xl border border-slate-200 overflow-hidden">
              <button
                type="button"
                onClick={() => toggleSalarySub('mode')}
                aria-expanded={openSalarySub === 'mode'}
                className="w-full min-h-[46px] px-3.5 py-2.5 flex items-center justify-between gap-2 text-left bg-slate-50/70 hover:bg-slate-100/80 transition-colors"
              >
                <span className="font-bold text-slate-900">1. Cách tính công & giờ chuẩn</span>
                <span className="inline-flex items-center gap-2 shrink-0">
                  <span className="font-mono-num text-[11px] font-semibold text-slate-600">
                    {salaryConfig.prorateByWorkDays
                      ? `${salaryConfig.standardWorkDays} công`
                      : 'Cố định'}{' '}
                    · {salaryConfig.hoursPerDay}h/ngày
                  </span>
                  <ChevronDown
                    className={`w-4 h-4 text-slate-400 transition-transform ${
                      openSalarySub === 'mode' ? 'rotate-180 text-slate-800' : ''
                    }`}
                  />
                </span>
              </button>

              {openSalarySub === 'mode' && (
                <div className="p-3.5 border-t border-slate-200 space-y-3.5 bg-white">
                  <div className="grid grid-cols-2 gap-2">
                    <button
                      type="button"
                      onClick={() => onUpdateSalaryConfig({ prorateByWorkDays: true })}
                      className={`min-h-[42px] px-3 py-2 rounded-xl text-xs font-bold border transition-colors ${
                        salaryConfig.prorateByWorkDays
                          ? 'bg-slate-900 text-white border-slate-900'
                          : 'bg-slate-50 text-slate-700 border-slate-200 hover:bg-slate-100'
                      }`}
                    >
                      Chia theo ngày công
                    </button>
                    <button
                      type="button"
                      onClick={() => onUpdateSalaryConfig({ prorateByWorkDays: false })}
                      className={`min-h-[42px] px-3 py-2 rounded-xl text-xs font-bold border transition-colors ${
                        !salaryConfig.prorateByWorkDays
                          ? 'bg-slate-900 text-white border-slate-900'
                          : 'bg-slate-50 text-slate-700 border-slate-200 hover:bg-slate-100'
                      }`}
                    >
                      Cố định đủ tháng
                    </button>
                  </div>

                  <div className="bg-amber-50 border border-amber-200 rounded-xl px-3 py-2 text-xs text-amber-950 space-y-1.5">
                    <div className="font-semibold">
                      Cột Ngày công: Tính theo Lương CB (
                      <span className="font-mono-num">
                        {formatVndFull(payslip.dailyBase)} đ/ngày
                      </span>
                      )
                    </div>
                    {salaryConfig.prorateByWorkDays && (
                      <label className="flex items-center justify-between gap-3 pt-1 border-t border-amber-200/70 cursor-pointer">
                        <span className="text-[11px] text-amber-900">
                          Phụ cấp & Hiệu suất cũng chia theo ngày công
                        </span>
                        <input
                          type="checkbox"
                          checked={salaryConfig.prorateAllowancesByWorkDays}
                          onChange={(e) =>
                            onUpdateSalaryConfig({ prorateAllowancesByWorkDays: e.target.checked })
                          }
                          className="w-4 h-4 accent-slate-900 shrink-0"
                        />
                      </label>
                    )}
                  </div>

                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div>
                      <label className="block text-slate-600 font-medium mb-1.5">
                        Ngày công chuẩn / tháng
                      </label>
                      <div className="flex gap-1.5">
                        {[24, 25, 26].map((d) => (
                          <button
                            key={d}
                            type="button"
                            onClick={() => onUpdateSalaryConfig({ standardWorkDays: d })}
                            className={`flex-1 min-h-[40px] rounded-xl font-bold font-mono-num border transition-colors ${
                              salaryConfig.standardWorkDays === d
                                ? 'bg-slate-900 text-white border-slate-900'
                                : 'bg-slate-50 text-slate-700 border-slate-200 hover:bg-slate-100'
                            }`}
                          >
                            {d}
                          </button>
                        ))}
                        <input
                          type="number"
                          min={1}
                          max={31}
                          value={salaryConfig.standardWorkDays}
                          onChange={(e) =>
                            onUpdateSalaryConfig({
                              standardWorkDays: Math.max(1, Number(e.target.value) || 26),
                            })
                          }
                          className="w-14 min-h-[40px] text-center border border-slate-200 rounded-xl font-mono-num font-bold focus:outline-none focus:ring-2 focus:ring-slate-900"
                        />
                      </div>
                    </div>

                    <div>
                      <label className="block text-slate-600 font-medium mb-1.5">
                        Số giờ làm chuẩn / ngày
                      </label>
                      <div className="flex gap-1.5">
                        {[8, 10, 12].map((h) => (
                          <button
                            key={h}
                            type="button"
                            onClick={() => onUpdateSalaryConfig({ hoursPerDay: h })}
                            className={`flex-1 min-h-[40px] rounded-xl font-bold font-mono-num border transition-colors ${
                              salaryConfig.hoursPerDay === h
                                ? 'bg-slate-900 text-white border-slate-900'
                                : 'bg-slate-50 text-slate-700 border-slate-200 hover:bg-slate-100'
                            }`}
                          >
                            {h}h
                          </button>
                        ))}
                        <input
                          type="number"
                          min={1}
                          max={24}
                          value={salaryConfig.hoursPerDay}
                          onChange={(e) =>
                            onUpdateSalaryConfig({
                              hoursPerDay: Math.max(1, Number(e.target.value) || 8),
                            })
                          }
                          className="w-14 min-h-[40px] text-center border border-slate-200 rounded-xl font-mono-num font-bold focus:outline-none focus:ring-2 focus:ring-slate-900"
                        />
                      </div>
                    </div>
                  </div>

                  <label className="flex items-center justify-between gap-3 pt-2 border-t border-slate-100 cursor-pointer">
                    <span className="text-slate-700 font-medium">
                      Trừ chuyên cần khi nghỉ VR / PB / KP
                    </span>
                    <input
                      type="checkbox"
                      checked={salaryConfig.deductAttendanceOnLeave}
                      onChange={(e) =>
                        onUpdateSalaryConfig({ deductAttendanceOnLeave: e.target.checked })
                      }
                      className="w-4 h-4 accent-slate-900 shrink-0"
                    />
                  </label>
                </div>
              )}
            </div>

            {/* Sub-item 2: Tăng ca, Chủ nhật, Làm lễ & Ca đêm */}
            <div className="rounded-xl border border-slate-200 overflow-hidden">
              <button
                type="button"
                onClick={() => toggleSalarySub('ot')}
                aria-expanded={openSalarySub === 'ot'}
                className="w-full min-h-[46px] px-3.5 py-2.5 flex items-center justify-between gap-2 text-left bg-slate-50/70 hover:bg-slate-100/80 transition-colors"
              >
                <span className="font-bold text-slate-900">
                  2. Hệ số % Tăng ca, Chủ nhật, Lễ & Ca đêm
                </span>
                <span className="inline-flex items-center gap-2 shrink-0">
                  <span className="font-mono-num text-[11px] font-semibold text-slate-600">
                    {getTierPercent(salaryConfig.otTargetKey)}% /{' '}
                    {getTierPercent(salaryConfig.nightOtTargetKey)}%
                  </span>
                  <ChevronDown
                    className={`w-4 h-4 text-slate-400 transition-transform ${
                      openSalarySub === 'ot' ? 'rotate-180 text-slate-800' : ''
                    }`}
                  />
                </span>
              </button>

              {openSalarySub === 'ot' && (
                <div className="p-3.5 border-t border-slate-200 space-y-3 bg-white">
                  <div className="grid grid-cols-2 gap-2">
                    <div>
                      <div className="text-[11px] font-medium text-slate-600 mb-1">
                        Cột Chủ nhật nhập theo
                      </div>
                      <div className="grid grid-cols-2 gap-1">
                        <button
                          type="button"
                          onClick={() => onUpdateSalaryConfig({ sundayMode: 'hours' })}
                          className={`min-h-[36px] rounded-lg font-bold border text-[11px] ${
                            salaryConfig.sundayMode === 'hours'
                              ? 'bg-slate-900 text-white border-slate-900'
                              : 'bg-slate-50 text-slate-700 border-slate-200'
                          }`}
                        >
                          Giờ
                        </button>
                        <button
                          type="button"
                          onClick={() => onUpdateSalaryConfig({ sundayMode: 'days' })}
                          className={`min-h-[36px] rounded-lg font-bold border text-[11px] ${
                            salaryConfig.sundayMode === 'days'
                              ? 'bg-slate-900 text-white border-slate-900'
                              : 'bg-slate-50 text-slate-700 border-slate-200'
                          }`}
                        >
                          Ngày ({salaryConfig.hoursPerDay}h)
                        </button>
                      </div>
                    </div>

                    <div>
                      <div className="text-[11px] font-medium text-slate-600 mb-1">
                        Cột Làm lễ nhập theo
                      </div>
                      <div className="grid grid-cols-2 gap-1">
                        <button
                          type="button"
                          onClick={() => onUpdateSalaryConfig({ holidayMode: 'hours' })}
                          className={`min-h-[36px] rounded-lg font-bold border text-[11px] ${
                            salaryConfig.holidayMode === 'hours'
                              ? 'bg-slate-900 text-white border-slate-900'
                              : 'bg-slate-50 text-slate-700 border-slate-200'
                          }`}
                        >
                          Giờ
                        </button>
                        <button
                          type="button"
                          onClick={() => onUpdateSalaryConfig({ holidayMode: 'days' })}
                          className={`min-h-[36px] rounded-lg font-bold border text-[11px] ${
                            salaryConfig.holidayMode === 'days'
                              ? 'bg-slate-900 text-white border-slate-900'
                              : 'bg-slate-50 text-slate-700 border-slate-200'
                          }`}
                        >
                          Ngày ({salaryConfig.hoursPerDay}h)
                        </button>
                      </div>
                    </div>
                  </div>

                  <div className="space-y-1.5">
                    <div className="text-[11px] font-bold text-slate-500">Ca ngày (bấm để chọn %)</div>
                    {renderOtPickerItem('otTargetKey', 'Tăng ca ngày thường', 'day')}
                    {renderOtPickerItem('sundayTargetKey', 'Làm Chủ nhật', 'day')}
                    {renderOtPickerItem('holidayTargetKey', 'Làm ngày Lễ', 'day')}
                  </div>

                  <div className="space-y-1.5 pt-2 border-t border-slate-100">
                    <label className="flex items-center justify-between gap-3 py-1 cursor-pointer">
                      <span className="text-xs font-bold text-indigo-950">
                        Tự cộng Phụ cấp ca đêm 30% ({salaryConfig.hoursPerDay}h/đêm)
                      </span>
                      <input
                        type="checkbox"
                        checked={salaryConfig.enableAutoNightAllowance}
                        onChange={(e) =>
                          onUpdateSalaryConfig({ enableAutoNightAllowance: e.target.checked })
                        }
                        className="w-4 h-4 accent-indigo-900 shrink-0"
                      />
                    </label>
                    <div className="text-[11px] font-bold text-indigo-900">
                      Ca đêm (bấm để chọn %)
                    </div>
                    {renderOtPickerItem('nightOtTargetKey', 'Tăng ca Ca đêm', 'night')}
                    {renderOtPickerItem('nightSundayTargetKey', 'Chủ nhật Ca đêm', 'night')}
                    {renderOtPickerItem('nightHolidayTargetKey', 'Làm lễ Ca đêm', 'night')}
                  </div>
                </div>
              )}
            </div>

            {/* Sub-item 3: Mức lương & phụ cấp */}
            <div className="rounded-xl border border-slate-200 overflow-hidden">
              <button
                type="button"
                onClick={() => toggleSalarySub('income')}
                aria-expanded={openSalarySub === 'income'}
                className="w-full min-h-[46px] px-3.5 py-2.5 flex items-center justify-between gap-2 text-left bg-slate-50/70 hover:bg-slate-100/80 transition-colors"
              >
                <span className="font-bold text-slate-900">3. Mức lương, phụ cấp & tiền cơm</span>
                <span className="inline-flex items-center gap-2 shrink-0">
                  <span className="font-mono-num text-[11px] font-semibold text-slate-600">
                    CB {formatVndFull(salaryConfig.luongCb)} · PC {formatVndFull(totalAllowance)}
                  </span>
                  <ChevronDown
                    className={`w-4 h-4 text-slate-400 transition-transform ${
                      openSalarySub === 'income' ? 'rotate-180 text-slate-800' : ''
                    }`}
                  />
                </span>
              </button>

              {openSalarySub === 'income' && (
                <div className="p-3.5 border-t border-slate-200 bg-white grid grid-cols-1 sm:grid-cols-2 gap-3">
                  {(
                    [
                      ['luongCb', 'Lương CB / tháng'],
                      ['hieuSuat', 'Hiệu suất / tháng'],
                      ['chuyenCan', 'Chuyên cần / tháng'],
                      ['hoTroDiLai', 'Hỗ trợ đi lại / tháng'],
                      ['hoTroNhaO', 'Hỗ trợ Nhà ở / tháng'],
                      ['phuCapKyNang', 'Phụ cấp kỹ năng / tháng'],
                      ['phuCapCv', 'Phụ cấp CV / tháng'],
                      ['phuCapTrachNhiem', 'Phụ cấp Trách nhiệm / tháng'],
                      ['troCapSinhHoat', 'Trợ cấp sinh hoạt / tháng'],
                      ['lienLac', 'Liên Lạc / tháng'],
                      ['thamNien', 'Thâm niên / tháng'],
                      ['mealAllowancePerDay', 'Tiền cơm / ngày đi làm'],
                    ] as const
                  ).map(([field, label]) => (
                    <div key={field}>
                      <label className="block text-[11px] font-medium text-slate-600 mb-1">
                        {label}
                      </label>
                      <input
                        type="text"
                        inputMode="numeric"
                        value={salaryConfig[field] ? salaryConfig[field].toLocaleString('en-US') : ''}
                        placeholder="0"
                        onChange={(e) => handleIntConfig(field, e.target.value)}
                        className="w-full min-h-[40px] border border-slate-200 rounded-xl px-3 py-2 text-right font-mono-num text-xs font-bold text-slate-900 focus:outline-none focus:ring-2 focus:ring-slate-900"
                      />
                    </div>
                  ))}
                </div>
              )}
            </div>

            {/* Sub-item 4: Bảo hiểm, Công đoàn & Khấu trừ */}
            <div className="rounded-xl border border-slate-200 overflow-hidden">
              <button
                type="button"
                onClick={() => toggleSalarySub('deduction')}
                aria-expanded={openSalarySub === 'deduction'}
                className="w-full min-h-[46px] px-3.5 py-2.5 flex items-center justify-between gap-2 text-left bg-slate-50/70 hover:bg-slate-100/80 transition-colors"
              >
                <span className="font-bold text-slate-900">4. Bảo hiểm, Công đoàn & Khấu trừ</span>
                <span className="inline-flex items-center gap-2 shrink-0">
                  <span className="font-mono-num text-[11px] font-semibold text-slate-600">
                    {salaryConfig.enableInsurance ? 'BH 10.5%' : 'Tắt BH'} · CĐ{' '}
                    {formatVndFull(salaryConfig.congDoan)}
                  </span>
                  <ChevronDown
                    className={`w-4 h-4 text-slate-400 transition-transform ${
                      openSalarySub === 'deduction' ? 'rotate-180 text-slate-800' : ''
                    }`}
                  />
                </span>
              </button>

              {openSalarySub === 'deduction' && (
                <div className="p-3.5 border-t border-slate-200 bg-white space-y-3">
                  <div className="space-y-2">
                    <label className="flex items-center justify-between gap-3 py-1 cursor-pointer">
                      <span className="text-slate-700 font-medium">Trừ BHXH, YT, TN (10.5%)</span>
                      <input
                        type="checkbox"
                        checked={salaryConfig.enableInsurance}
                        onChange={(e) => onUpdateSalaryConfig({ enableInsurance: e.target.checked })}
                        className="w-4 h-4 accent-slate-900 shrink-0"
                      />
                    </label>

                    {salaryConfig.enableInsurance && (
                      <label className="flex items-center justify-between gap-3 py-1 pl-3 border-l-2 border-slate-200 cursor-pointer">
                        <span className="text-slate-600">
                          Mức đóng BHXH tự động bằng Lương CB
                        </span>
                        <input
                          type="checkbox"
                          checked={salaryConfig.insuranceUseBaseSalary}
                          onChange={(e) =>
                            onUpdateSalaryConfig({ insuranceUseBaseSalary: e.target.checked })
                          }
                          className="w-4 h-4 accent-slate-900 shrink-0"
                        />
                      </label>
                    )}

                    <label className="flex items-center justify-between gap-3 py-1 cursor-pointer">
                      <span className="text-slate-700 font-medium">Truy thu BHYT 4.5%</span>
                      <input
                        type="checkbox"
                        checked={salaryConfig.enableTruyBhyt}
                        onChange={(e) =>
                          onUpdateSalaryConfig({ enableTruyBhyt: e.target.checked })
                        }
                        className="w-4 h-4 accent-slate-900 shrink-0"
                      />
                    </label>
                  </div>

                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-2 border-t border-slate-100">
                    {!salaryConfig.insuranceUseBaseSalary && salaryConfig.enableInsurance && (
                      <div>
                        <label className="block text-[11px] font-medium text-slate-600 mb-1">
                          Mức lương đóng BHXH riêng
                        </label>
                        <input
                          type="text"
                          inputMode="numeric"
                          value={
                            salaryConfig.insuranceBase
                              ? salaryConfig.insuranceBase.toLocaleString('en-US')
                              : ''
                          }
                          placeholder="0"
                          onChange={(e) => handleIntConfig('insuranceBase', e.target.value)}
                          className="w-full min-h-[40px] border border-slate-200 rounded-xl px-3 py-2 text-right font-mono-num text-xs font-bold text-slate-900 focus:outline-none focus:ring-2 focus:ring-slate-900"
                        />
                      </div>
                    )}
                    {(
                      [
                        ['congDoan', 'Công Đoàn / tháng'],
                        ['thueTncnDefault', 'Thuế TNCN / tháng'],
                        ['khauTruDefault', 'Khấu trừ khác / tháng'],
                      ] as const
                    ).map(([field, label]) => (
                      <div key={field}>
                        <label className="block text-[11px] font-medium text-slate-600 mb-1">
                          {label}
                        </label>
                        <input
                          type="text"
                          inputMode="numeric"
                          value={
                            salaryConfig[field] ? salaryConfig[field].toLocaleString('en-US') : ''
                          }
                          placeholder="0"
                          onChange={(e) => handleIntConfig(field, e.target.value)}
                          className="w-full min-h-[40px] border border-slate-200 rounded-xl px-3 py-2 text-right font-mono-num text-xs font-bold text-slate-900 focus:outline-none focus:ring-2 focus:ring-slate-900"
                        />
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>

            {/* Sub-item 5: Xem trước đồng bộ */}
            <div className="rounded-xl border border-slate-200 overflow-hidden">
              <button
                type="button"
                onClick={() => toggleSalarySub('preview')}
                aria-expanded={openSalarySub === 'preview'}
                className="w-full min-h-[46px] px-3.5 py-2.5 flex items-center justify-between gap-2 text-left bg-slate-50/70 hover:bg-slate-100/80 transition-colors"
              >
                <span className="font-bold text-slate-900">
                  5. Tóm tắt đồng bộ Phiếu lương ({m}/{y})
                </span>
                <span className="inline-flex items-center gap-2 shrink-0">
                  <span className="font-mono-num text-[11px] font-extrabold text-emerald-700">
                    {formatVndFull(payslip.thucLanh)} đ
                  </span>
                  <ChevronDown
                    className={`w-4 h-4 text-slate-400 transition-transform ${
                      openSalarySub === 'preview' ? 'rotate-180 text-slate-800' : ''
                    }`}
                  />
                </span>
              </button>

              {openSalarySub === 'preview' && (
                <div className="p-3.5 border-t border-slate-200 bg-white space-y-2.5">
                  <div className="bg-slate-50 border border-slate-200 rounded-xl p-3 space-y-1.5 text-xs">
                    <div className="flex justify-between">
                      <span className="text-slate-600">Lương 1 ngày công</span>
                      <span className="font-bold font-mono-num text-slate-900">
                        {formatVndFull(payslip.dailyBase)} đ
                      </span>
                    </div>
                    <div className="flex justify-between">
                      <span className="text-slate-600">Lương 1 giờ · Tăng ca 150%</span>
                      <span className="font-bold font-mono-num text-slate-900">
                        {formatVndFull(payslip.hourlyBase)} đ ·{' '}
                        {formatVndFull(payslip.hourlyBase * 1.5)} đ/h
                      </span>
                    </div>
                    <div className="flex justify-between">
                      <span className="text-slate-600">BHXH, YT, TN (10.5%)</span>
                      <span className="font-bold font-mono-num text-slate-900">
                        {salaryConfig.enableInsurance
                          ? `${formatVndFull(effectiveInsuranceBase * 0.105)} đ`
                          : '0 đ (đang tắt)'}
                      </span>
                    </div>
                    <div className="flex justify-between pt-1.5 border-t border-slate-200">
                      <span className="font-bold text-slate-900">
                        Thực lãnh hiện tại ({totals.paidDays}/{salaryConfig.standardWorkDays} công)
                      </span>
                      <span className="font-extrabold font-mono-num text-emerald-700">
                        {formatVndFull(payslip.thucLanh)} đ
                      </span>
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={onOpenPayslip}
                    className="w-full min-h-[42px] rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-bold transition-colors"
                  >
                    Mở Phiếu lương tháng {m}/{y}
                  </button>
                </div>
              )}
            </div>
          </div>
        )}
      </section>

      {/* MỤC 2: SAO LƯU & CHUYỂN DỮ LIỆU */}
      <section className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
        <button
          type="button"
          onClick={() => toggleSection('backup')}
          aria-expanded={openSection === 'backup'}
          className="w-full p-4 sm:p-5 flex items-center justify-between gap-3 text-left hover:bg-slate-50 transition-colors"
        >
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-10 h-10 rounded-xl bg-slate-900 text-white flex items-center justify-center shrink-0">
              <Database className="w-5 h-5" />
            </div>
            <div className="min-w-0">
              <h2 className="text-sm sm:text-base font-bold text-slate-900">
                Sao lưu & Chuyển dữ liệu
              </h2>
              <p className="text-xs text-slate-500 mt-0.5 truncate">
                Đang lưu {countDays} ngày công · Xuất/nhập file JSON & Gmail
              </p>
            </div>
          </div>
          <ChevronDown
            className={`w-5 h-5 text-slate-400 shrink-0 transition-transform duration-200 ${
              openSection === 'backup' ? 'rotate-180 text-slate-800' : ''
            }`}
          />
        </button>

        {openSection === 'backup' && (
          <div className="px-3.5 sm:px-5 pb-4 pt-2 border-t border-slate-100 space-y-2 text-xs">
            {/* Sub-item 1: JSON */}
            <div className="rounded-xl border border-slate-200 overflow-hidden">
              <button
                type="button"
                onClick={() => toggleBackupSub('json')}
                aria-expanded={openBackupSub === 'json'}
                className="w-full min-h-[46px] px-3.5 py-2.5 flex items-center justify-between gap-2 text-left bg-slate-50/70 hover:bg-slate-100/80 transition-colors"
              >
                <span className="font-bold text-slate-900">1. Chuyển dữ liệu bằng file (.json)</span>
                <span className="inline-flex items-center gap-2 shrink-0">
                  <span className="font-mono-num text-[11px] font-semibold text-slate-600">
                    {countDays} ngày
                  </span>
                  <ChevronDown
                    className={`w-4 h-4 text-slate-400 transition-transform ${
                      openBackupSub === 'json' ? 'rotate-180 text-slate-800' : ''
                    }`}
                  />
                </span>
              </button>
              {openBackupSub === 'json' && (
                <div className="p-3.5 border-t border-slate-200 bg-white space-y-2.5">
                  <p className="text-xs text-slate-500">
                    Xuất file để sao lưu hoặc chuyển toàn bộ bảng công và mức lương sang máy khác.
                  </p>
                  <div className="grid grid-cols-2 gap-2.5">
                    <button
                      type="button"
                      onClick={handleExportJson}
                      className="min-h-[44px] py-2.5 px-3 rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-bold transition-colors flex items-center justify-center gap-1.5"
                    >
                      <Download className="w-4 h-4" />
                      <span>Xuất file JSON</span>
                    </button>
                    <label className="min-h-[44px] py-2.5 px-3 rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-800 text-xs font-bold transition-colors flex items-center justify-center gap-1.5 cursor-pointer">
                      <Upload className="w-4 h-4" />
                      <span>Nhập file JSON</span>
                      <input
                        type="file"
                        accept=".json,application/json"
                        onChange={handleImportFile}
                        className="hidden"
                      />
                    </label>
                  </div>
                </div>
              )}
            </div>

            {/* Sub-item 2: Gmail */}
            <div className="rounded-xl border border-slate-200 overflow-hidden">
              <button
                type="button"
                onClick={() => toggleBackupSub('gmail')}
                aria-expanded={openBackupSub === 'gmail'}
                className="w-full min-h-[46px] px-3.5 py-2.5 flex items-center justify-between gap-2 text-left bg-slate-50/70 hover:bg-slate-100/80 transition-colors"
              >
                <span className="font-bold text-slate-900">2. Gửi bản sao lưu qua Gmail</span>
                <span className="inline-flex items-center gap-2 shrink-0 max-w-[45%]">
                  <span className="font-mono-num text-[11px] font-semibold text-slate-600 truncate">
                    {state.settings.lastGmailBackup
                      ? state.settings.lastGmailBackup
                      : state.settings.gmailEmail || 'Chưa gửi'}
                  </span>
                  <ChevronDown
                    className={`w-4 h-4 text-slate-400 shrink-0 transition-transform ${
                      openBackupSub === 'gmail' ? 'rotate-180 text-slate-800' : ''
                    }`}
                  />
                </span>
              </button>
              {openBackupSub === 'gmail' && (
                <div className="p-3.5 border-t border-slate-200 bg-white space-y-3">
                  <input
                    id="settingGmail"
                    type="email"
                    placeholder="Nhập Gmail của bạn (vd: tenban@gmail.com)"
                    value={state.settings.gmailEmail}
                    onChange={(e) => onUpdateSettings({ gmailEmail: e.target.value.trim() })}
                    className="w-full text-sm border border-slate-200 rounded-xl px-3.5 py-2.5 focus:outline-none focus:ring-2 focus:ring-slate-900"
                  />
                  <div className="flex gap-2.5">
                    <a
                      href={gmailHref}
                      target="_blank"
                      rel="noopener noreferrer"
                      onClick={handleMarkGmailBackup}
                      className="flex-1 min-h-[44px] py-2.5 px-3 rounded-xl bg-rose-600 hover:bg-rose-700 text-white text-xs font-bold transition-colors flex items-center justify-center gap-1.5"
                    >
                      <Mail className="w-4 h-4" />
                      <span>Gửi qua Gmail</span>
                    </a>
                    <button
                      type="button"
                      onClick={handleCopyBackup}
                      className="min-h-[44px] py-2.5 px-3.5 rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-800 text-xs font-bold transition-colors inline-flex items-center gap-1.5"
                    >
                      <Copy className="w-4 h-4" />
                      <span>Sao chép</span>
                    </button>
                  </div>
                </div>
              )}
            </div>

            {/* Sub-item 3: Phép năm */}
            <div className="rounded-xl border border-slate-200 overflow-hidden">
              <button
                type="button"
                onClick={() => toggleBackupSub('leave')}
                aria-expanded={openBackupSub === 'leave'}
                className="w-full min-h-[46px] px-3.5 py-2.5 flex items-center justify-between gap-2 text-left bg-slate-50/70 hover:bg-slate-100/80 transition-colors"
              >
                <span className="font-bold text-slate-900">3. Số ngày phép năm (PN) trong năm</span>
                <span className="inline-flex items-center gap-2 shrink-0">
                  <span className="font-mono-num text-[11px] font-semibold text-slate-600">
                    {state.settings.annualLeaveTotal} ngày/năm
                  </span>
                  <ChevronDown
                    className={`w-4 h-4 text-slate-400 transition-transform ${
                      openBackupSub === 'leave' ? 'rotate-180 text-slate-800' : ''
                    }`}
                  />
                </span>
              </button>
              {openBackupSub === 'leave' && (
                <div className="p-3.5 border-t border-slate-200 bg-white flex items-center justify-between gap-3">
                  <span className="text-xs text-slate-600">
                    Dùng để theo dõi số ngày phép năm còn lại
                  </span>
                  <input
                    id="annualLeaveInput"
                    type="number"
                    min={0}
                    max={30}
                    value={state.settings.annualLeaveTotal}
                    onChange={(e) =>
                      onUpdateSettings({
                        annualLeaveTotal: Math.max(0, Number(e.target.value) || 0),
                      })
                    }
                    className="w-20 min-h-[40px] text-sm font-bold text-center border border-slate-200 rounded-xl px-2 font-mono-num focus:outline-none focus:ring-2 focus:ring-slate-900"
                  />
                </div>
              )}
            </div>
          </div>
        )}
      </section>

      {/* MỤC 3: THÔNG BÁO NHẮC CHẤM CÔNG */}
      <section className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
        <button
          type="button"
          onClick={() => toggleSection('reminder')}
          aria-expanded={openSection === 'reminder'}
          className="w-full p-4 sm:p-5 flex items-center justify-between gap-3 text-left hover:bg-slate-50 transition-colors"
        >
          <div className="flex items-center gap-3 min-w-0">
            <div
              className={`w-10 h-10 rounded-xl flex items-center justify-center shrink-0 transition-colors ${
                state.settings.reminderEnabled
                  ? 'bg-emerald-600 text-white'
                  : 'bg-slate-100 text-slate-500'
              }`}
            >
              <Bell className="w-5 h-5" />
            </div>
            <div className="min-w-0">
              <h2 className="text-sm sm:text-base font-bold text-slate-900">
                Thông báo nhắc chấm công
              </h2>
              <p className="text-xs text-slate-500 mt-0.5 truncate">
                {state.settings.reminderEnabled
                  ? `Đang bật · Nhắc lúc ${state.settings.reminderTime}`
                  : 'Đang tắt · Bật để nhắc tích công hàng ngày'}
              </p>
            </div>
          </div>
          <ChevronDown
            className={`w-5 h-5 text-slate-400 shrink-0 transition-transform duration-200 ${
              openSection === 'reminder' ? 'rotate-180 text-slate-800' : ''
            }`}
          />
        </button>

        {openSection === 'reminder' && (
          <div className="px-3.5 sm:px-5 pb-4 pt-3 border-t border-slate-100 space-y-2.5 text-xs">
            {/* Bật / tắt nhanh */}
            <div className="flex items-center justify-between gap-3 rounded-xl border border-slate-200 px-3.5 py-2.5 bg-slate-50/70">
              <span className="font-bold text-slate-900">Bật thông báo nhắc hàng ngày</span>
              <label className="relative inline-flex items-center cursor-pointer shrink-0">
                <input
                  type="checkbox"
                  aria-label="Bật tắt thông báo nhắc chấm công"
                  checked={state.settings.reminderEnabled}
                  onChange={(e) => {
                    const checked = e.target.checked;
                    onUpdateSettings({ reminderEnabled: checked });
                    if (
                      checked &&
                      'Notification' in window &&
                      Notification.permission === 'default'
                    ) {
                      Notification.requestPermission().catch(() => {});
                    }
                    onToast(
                      checked
                        ? `Đã bật nhắc chấm công lúc ${state.settings.reminderTime}`
                        : 'Đã tắt nhắc chấm công'
                    );
                  }}
                  className="sr-only peer"
                />
                <div className="w-12 h-7 bg-slate-200 rounded-full peer peer-checked:after:translate-x-5 peer-checked:after:border-white after:content-[''] after:absolute after:top-[3px] after:left-[3px] after:bg-white after:border-slate-300 after:border after:rounded-full after:h-[22px] after:w-[22px] after:transition-all peer-checked:bg-emerald-600" />
              </label>
            </div>

            {/* Sub-item 1: Giờ nhắc & Lịch lặp lại */}
            <div className="rounded-xl border border-slate-200 overflow-hidden">
              <button
                type="button"
                onClick={() => toggleReminderSub('schedule')}
                aria-expanded={openReminderSub === 'schedule'}
                className="w-full min-h-[46px] px-3.5 py-2.5 flex items-center justify-between gap-2 text-left bg-slate-50/70 hover:bg-slate-100/80 transition-colors"
              >
                <span className="font-bold text-slate-900">1. Giờ nhắc & Lịch lặp lại</span>
                <span className="inline-flex items-center gap-2 shrink-0">
                  <span className="font-mono-num text-[11px] font-semibold text-slate-600">
                    {state.settings.reminderTime} ·{' '}
                    {state.settings.reminderDays === 'workdays' ? 'T2–T7' : 'Cả tuần'}
                  </span>
                  <ChevronDown
                    className={`w-4 h-4 text-slate-400 transition-transform ${
                      openReminderSub === 'schedule' ? 'rotate-180 text-slate-800' : ''
                    }`}
                  />
                </span>
              </button>

              {openReminderSub === 'schedule' && (
                <div className="p-3.5 border-t border-slate-200 bg-white space-y-3.5">
                  <div>
                    <div className="flex items-center justify-between mb-1.5">
                      <label htmlFor="settingReminderTime" className="text-xs font-bold text-slate-800">
                        Giờ nhắc
                      </label>
                      <span className="text-[11px] text-slate-400">Chọn nhanh hoặc tự nhập</span>
                    </div>
                    <div className="flex flex-wrap items-center gap-2">
                      {['17:00', '17:30', '18:00', '20:00'].map((preset) => {
                        const active = state.settings.reminderTime === preset;
                        return (
                          <button
                            key={preset}
                            type="button"
                            onClick={() => onUpdateSettings({ reminderTime: preset })}
                            className={`min-h-[40px] px-3 rounded-xl text-xs font-bold font-mono-num border transition-colors ${
                              active
                                ? 'bg-slate-900 text-white border-slate-900'
                                : 'bg-slate-50 text-slate-700 border-slate-200 hover:bg-slate-100'
                            }`}
                          >
                            {preset}
                          </button>
                        );
                      })}
                      <input
                        id="settingReminderTime"
                        type="time"
                        value={state.settings.reminderTime}
                        onChange={(e) => onUpdateSettings({ reminderTime: e.target.value || '17:30' })}
                        className="flex-1 min-w-[110px] min-h-[40px] text-sm border border-slate-200 rounded-xl px-3 font-mono-num font-semibold focus:outline-none focus:ring-2 focus:ring-slate-900"
                      />
                    </div>
                  </div>

                  <div>
                    <label className="block text-xs font-bold text-slate-800 mb-1.5">
                      Lịch lặp lại
                    </label>
                    <div className="grid grid-cols-2 gap-2">
                      <button
                        type="button"
                        onClick={() => onUpdateSettings({ reminderDays: 'workdays' })}
                        className={`min-h-[42px] px-3 rounded-xl text-xs font-bold border transition-colors ${
                          state.settings.reminderDays === 'workdays'
                            ? 'bg-emerald-600 text-white border-emerald-600'
                            : 'bg-slate-50 text-slate-700 border-slate-200 hover:bg-slate-100'
                        }`}
                      >
                        Thứ 2 – Thứ 7
                      </button>
                      <button
                        type="button"
                        onClick={() => onUpdateSettings({ reminderDays: 'everyday' })}
                        className={`min-h-[42px] px-3 rounded-xl text-xs font-bold border transition-colors ${
                          state.settings.reminderDays === 'everyday'
                            ? 'bg-emerald-600 text-white border-emerald-600'
                            : 'bg-slate-50 text-slate-700 border-slate-200 hover:bg-slate-100'
                        }`}
                      >
                        Hàng ngày (cả CN)
                      </button>
                    </div>
                  </div>
                </div>
              )}
            </div>

            {/* Sub-item 2: Kiểm tra thông báo */}
            <div className="rounded-xl border border-slate-200 overflow-hidden">
              <button
                type="button"
                onClick={() => toggleReminderSub('test')}
                aria-expanded={openReminderSub === 'test'}
                className="w-full min-h-[46px] px-3.5 py-2.5 flex items-center justify-between gap-2 text-left bg-slate-50/70 hover:bg-slate-100/80 transition-colors"
              >
                <span className="font-bold text-slate-900">2. Kiểm tra thông báo trên máy</span>
                <ChevronDown
                  className={`w-4 h-4 text-slate-400 transition-transform ${
                    openReminderSub === 'test' ? 'rotate-180 text-slate-800' : ''
                  }`}
                />
              </button>

              {openReminderSub === 'test' && (
                <div className="p-3.5 border-t border-slate-200 bg-white space-y-2.5">
                  <div className="text-xs text-slate-500">{permissionHint}</div>
                  <button
                    type="button"
                    onClick={onTestReminder}
                    className="w-full min-h-[44px] py-2.5 px-4 rounded-xl bg-emerald-50 hover:bg-emerald-100 text-emerald-800 border border-emerald-200 text-xs font-bold transition-colors"
                  >
                    Gửi thông báo thử ngay
                  </button>
                </div>
              )}
            </div>
          </div>
        )}
      </section>

      {/* MỤC 4: CÀI ĐẶT ỨNG DỤNG & ĐÓNG GÓI APK (PWABUILDER) */}
      <section className="bg-white rounded-2xl border border-slate-200 overflow-hidden">
        <button
          type="button"
          onClick={() => toggleSection('app')}
          aria-expanded={openSection === 'app'}
          className="w-full p-4 sm:p-5 flex items-center justify-between gap-3 text-left hover:bg-slate-50 transition-colors"
        >
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-10 h-10 rounded-xl bg-emerald-100 text-emerald-800 flex items-center justify-center shrink-0">
              <Smartphone className="w-5 h-5" />
            </div>
            <div className="min-w-0">
              <h2 className="text-sm sm:text-base font-bold text-slate-900">
                Cài đặt ứng dụng & Đóng gói APK
              </h2>
              <p className="text-xs text-slate-500 mt-0.5 truncate">
                Sẵn sàng PWA offline · Hướng dẫn tạo file .apk qua PWABuilder
              </p>
            </div>
          </div>
          <ChevronDown
            className={`w-5 h-5 text-slate-400 shrink-0 transition-transform duration-200 ${
              openSection === 'app' ? 'rotate-180 text-slate-800' : ''
            }`}
          />
        </button>

        {openSection === 'app' && (
          <div className="px-4 sm:px-5 pb-5 pt-4 border-t border-slate-100 space-y-3.5 text-xs">
            <PWAInstallButton />

            <div className="bg-slate-50 border border-slate-200 rounded-xl p-3.5 space-y-2 leading-relaxed text-slate-700">
              <div className="font-bold text-slate-900">Các bước đóng gói file .APK online qua PWABuilder:</div>
              <ol className="list-decimal pl-4 space-y-1">
                <li>
                  Triển khai bản web này lên một đường dẫn công khai HTTPS (ví dụ Vercel, Netlify, Cloudflare Pages hoặc GitHub Pages).
                </li>
                <li>
                  Mở trang <strong>pwabuilder.com</strong>, dán link web công khai của bạn vào ô tìm kiếm và bấm <strong>Start</strong>.
                </li>
                <li>
                  Khi PWABuilder kiểm tra đạt chuẩn Manifest & Service Worker, chọn <strong>Package for stores → Android → Generate Package</strong>.
                </li>
                <li>
                  Giải nén file tải về để lấy file <strong>.apk</strong> và cài trực tiếp lên điện thoại Android.
                </li>
              </ol>
            </div>
          </div>
        )}
      </section>

      {/* In-Page Confirm Import Modal */}
      {confirmImport && (
        <div className="fixed inset-0 z-50 bg-slate-900/50 backdrop-blur-xs flex items-center justify-center p-4">
          <div className="bg-white w-full max-w-xs rounded-2xl p-5 space-y-4 shadow-2xl border border-slate-200">
            <h3 className="text-sm font-bold text-slate-900">Nhập dữ liệu</h3>
            <p className="text-xs text-slate-600 leading-relaxed">
              Dữ liệu mới sẽ thay thế dữ liệu bảng công và cấu hình hiện tại. Bạn có muốn tiếp tục?
            </p>
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => setConfirmImport(null)}
                className="flex-1 min-h-[44px] rounded-xl bg-slate-100 hover:bg-slate-200 text-slate-700 text-xs font-bold"
              >
                Không
              </button>
              <button
                type="button"
                onClick={() => {
                  onImportState(confirmImport);
                  setConfirmImport(null);
                  onToast('Đã nhập dữ liệu thành công');
                }}
                className="flex-1 min-h-[44px] rounded-xl bg-rose-600 hover:bg-rose-700 text-white text-xs font-bold"
              >
                Đồng ý
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
