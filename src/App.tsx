import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { BarChart3, CalendarDays, CircleDollarSign, Settings } from 'lucide-react';
import { AttendanceGrid } from './components/AttendanceGrid';
import { OfflineIndicator } from './components/OfflineIndicator';
import { PWAInstallButton } from './components/PWAInstallButton';
import { PayslipView } from './components/PayslipView';
import { SettingsSectionId, SettingsView } from './components/SettingsView';
import { StatsView } from './components/StatsView';
import { AppState, OtRateKey, PayslipLineKey, SalaryConfig, TabId, WorkShift } from './types';
import { calculatePayslip } from './utils/salary';
import {
  getMonthTotals,
  loadState,
  pad2,
  saveState,
  todayStr,
} from './utils/storage';

export default function App() {
  const [state, setState] = useState<AppState>(() => loadState());
  const [openSettingsSection, setOpenSettingsSection] = useState<SettingsSectionId | null>(null);
  const [toastMsg, setToastMsg] = useState<string | null>(null);
  const toastTimerRef = useRef<number | null>(null);
  const lastRemindedRef = useRef<string>('');

  const showToast = useCallback((msg: string) => {
    setToastMsg(msg);
    if (toastTimerRef.current) {
      window.clearTimeout(toastTimerRef.current);
    }
    toastTimerRef.current = window.setTimeout(() => {
      setToastMsg(null);
    }, 2500);
  }, []);

  useEffect(() => {
    saveState(state);
  }, [state]);

  const fireReminderNotification = useCallback(
    (isTest = false) => {
      const title = 'Nhắc chấm công hôm nay';
      const body = isTest
        ? 'Thông báo nhắc chấm công đang hoạt động!'
        : 'Đừng quên tích ngày công và tăng ca hôm nay nhé.';
      try {
        if ('Notification' in window) {
          if (Notification.permission === 'granted') {
            new Notification(title, { body });
          } else if (Notification.permission !== 'denied') {
            Notification.requestPermission().then((perm) => {
              if (perm === 'granted') {
                new Notification(title, { body });
              }
            });
          }
        }
      } catch {
        // Fallback to in-app toast
      }
      showToast(body);
    },
    [showToast]
  );

  useEffect(() => {
    const id = window.setInterval(() => {
      if (!state.settings.reminderEnabled) return;
      const now = new Date();
      if (state.settings.reminderDays === 'workdays' && now.getDay() === 0) return;
      const hhmm = `${pad2(now.getHours())}:${pad2(now.getMinutes())}`;
      const key = `${todayStr()}_${hhmm}`;
      if (hhmm === state.settings.reminderTime && lastRemindedRef.current !== key) {
        lastRemindedRef.current = key;
        fireReminderNotification(false);
      }
    }, 15000);
    return () => window.clearInterval(id);
  }, [
    state.settings.reminderEnabled,
    state.settings.reminderTime,
    state.settings.reminderDays,
    fireReminderNotification,
  ]);

  const totals = useMemo(
    () => getMonthTotals(state.gridData, state.currentMonth),
    [state.gridData, state.currentMonth]
  );

  const payslip = useMemo(
    () =>
      calculatePayslip(
        totals,
        state.salaryConfig,
        state.monthlyPayslips[state.currentMonth]
      ),
    [totals, state.salaryConfig, state.monthlyPayslips, state.currentMonth]
  );

  const handleSetTab = (tab: TabId) => {
    setOpenSettingsSection(null);
    setState((prev) => ({ ...prev, activeTab: tab }));
  };

  const handleOpenSalarySettings = () => {
    setOpenSettingsSection('salary');
    setState((prev) => ({ ...prev, activeTab: 'settings' }));
  };

  const handleShiftMonth = (delta: number) => {
    setState((prev) => {
      const [y, m] = prev.currentMonth.split('-').map(Number);
      const dt = new Date(y, m - 1 + delta, 1);
      return {
        ...prev,
        currentMonth: `${dt.getFullYear()}-${pad2(dt.getMonth() + 1)}`,
      };
    });
  };

  const handleSelectMonth = (ym: string) => {
    setState((prev) => ({ ...prev, currentMonth: ym }));
  };

  const handleUpdateCell = (
    dateKey: string,
    col: 'work' | 'ot' | 'sun' | 'holiday',
    value: string,
    shift?: WorkShift
  ) => {
    setState((prev) => {
      const currentCell = prev.gridData[dateKey] || { work: '', ot: '', sun: '', holiday: '' };
      const nextCell = { ...currentCell, [col]: value };
      if (shift === 'night') {
        nextCell.shift = 'night';
      } else if (shift === 'day') {
        delete nextCell.shift;
      }
      const nextGrid = { ...prev.gridData };
      if (!nextCell.work && !nextCell.ot && !nextCell.sun && !nextCell.holiday) {
        delete nextGrid[dateKey];
      } else {
        nextGrid[dateKey] = nextCell;
      }
      return { ...prev, gridData: nextGrid };
    });
  };

  const handleUpdateShift = (dateKey: string, shift: WorkShift) => {
    setState((prev) => {
      const currentCell = prev.gridData[dateKey];
      if (!currentCell) return prev;
      const nextCell = { ...currentCell };
      if (shift === 'night') {
        nextCell.shift = 'night';
      } else {
        delete nextCell.shift;
      }
      return {
        ...prev,
        gridData: {
          ...prev.gridData,
          [dateKey]: nextCell,
        },
      };
    });
  };

  const handleUpdateSalaryConfig = (patch: Partial<SalaryConfig>) => {
    setState((prev) => ({
      ...prev,
      salaryConfig: { ...prev.salaryConfig, ...patch },
    }));
  };

  const handleSetLineOverride = (key: PayslipLineKey, value: number | undefined) => {
    setState((prev) => {
      const monthKey = prev.currentMonth;
      const cur = prev.monthlyPayslips[monthKey] || { overrides: {}, hours: {} };
      const nextOverrides = { ...cur.overrides };
      if (value === undefined) {
        delete nextOverrides[key];
      } else {
        nextOverrides[key] = value;
      }
      return {
        ...prev,
        monthlyPayslips: {
          ...prev.monthlyPayslips,
          [monthKey]: { ...cur, overrides: nextOverrides },
        },
      };
    });
  };

  const handleSetLineHours = (key: OtRateKey, hours: number | undefined) => {
    setState((prev) => {
      const monthKey = prev.currentMonth;
      const cur = prev.monthlyPayslips[monthKey] || { overrides: {}, hours: {} };
      const nextHours = { ...cur.hours };
      if (hours === undefined || hours === 0) {
        delete nextHours[key];
      } else {
        nextHours[key] = hours;
      }
      return {
        ...prev,
        monthlyPayslips: {
          ...prev.monthlyPayslips,
          [monthKey]: { ...cur, hours: nextHours },
        },
      };
    });
  };

  const handleResetMonthPayslip = () => {
    setState((prev) => {
      const next = { ...prev.monthlyPayslips };
      delete next[prev.currentMonth];
      return { ...prev, monthlyPayslips: next };
    });
  };

  const handleQuickTickToday = () => {
    const today = todayStr();
    handleUpdateCell(today, 'work', '1');
    setState((prev) => ({
      ...prev,
      currentMonth: today.slice(0, 7),
      activeTab: 'grid',
    }));
    showToast('Đã chấm 1 công cho hôm nay');
  };

  const navItems: { id: TabId; label: string; icon: typeof CalendarDays }[] = [
    { id: 'grid', label: 'Bảng công', icon: CalendarDays },
    { id: 'salary', label: 'Tính lương', icon: CircleDollarSign },
    { id: 'stats', label: 'Thống kê', icon: BarChart3 },
    { id: 'settings', label: 'Cài đặt', icon: Settings },
  ];

  return (
    <div className="min-h-screen bg-slate-100 text-slate-900 flex flex-col">
      {/* Desktop Top Navigation Bar (Three-Zone Contract) */}
      <header className="no-print hidden lg:block sticky top-0 z-30 bg-white/95 backdrop-blur-md border-b border-slate-200">
        <div className="max-w-6xl mx-auto px-6 h-16 flex items-center justify-between gap-8">
          <button
            type="button"
            onClick={() => handleSetTab('grid')}
            className="text-lg font-extrabold tracking-tight text-slate-900 whitespace-nowrap shrink-0"
          >
            Chấm Công Cá Nhân
          </button>

          <nav className="flex items-center gap-6">
            {navItems.map((item) => {
              const active = state.activeTab === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => handleSetTab(item.id)}
                  className={`py-1 text-sm font-semibold whitespace-nowrap shrink-0 border-b-2 transition-colors ${
                    active
                      ? 'text-slate-900 border-slate-900'
                      : 'text-slate-500 border-transparent hover:text-slate-900'
                  }`}
                >
                  {item.label}
                </button>
              );
            })}
          </nav>

          <div className="flex items-center gap-2 shrink-0">
            <PWAInstallButton compact />
            <button
              type="button"
              onClick={handleQuickTickToday}
              className="px-4 py-2 min-h-[40px] rounded-xl bg-slate-900 hover:bg-slate-800 text-white text-xs font-bold whitespace-nowrap shrink-0 transition-colors"
            >
              Chấm 1 công hôm nay
            </button>
          </div>
        </div>
      </header>

      {/* Main Content Area */}
      <main className="print-full flex-1 w-full max-w-6xl mx-auto px-3 sm:px-6 pt-3 sm:pt-6 pb-24 lg:pb-10">
        {state.activeTab === 'grid' && (
          <AttendanceGrid
            currentMonth={state.currentMonth}
            gridData={state.gridData}
            totals={totals}
            annualLeaveTotal={state.settings.annualLeaveTotal}
            onUpdateCell={handleUpdateCell}
            onUpdateShift={handleUpdateShift}
            onSelectMonth={handleSelectMonth}
            onShiftMonth={handleShiftMonth}
            onToast={showToast}
          />
        )}

        {state.activeTab === 'salary' && (
          <PayslipView
            currentMonth={state.currentMonth}
            totals={totals}
            salaryConfig={state.salaryConfig}
            monthlyInput={state.monthlyPayslips[state.currentMonth]}
            payslip={payslip}
            onShiftMonth={handleShiftMonth}
            onOpenSalarySettings={handleOpenSalarySettings}
            onSetLineOverride={handleSetLineOverride}
            onSetLineHours={handleSetLineHours}
            onResetMonthPayslip={handleResetMonthPayslip}
            onToast={showToast}
          />
        )}

        {state.activeTab === 'stats' && (
          <StatsView
            currentMonth={state.currentMonth}
            totals={totals}
            annualLeaveTotal={state.settings.annualLeaveTotal}
            payslip={payslip}
            onShiftMonth={handleShiftMonth}
          />
        )}

        {state.activeTab === 'settings' && (
          <SettingsView
            state={state}
            totals={totals}
            payslip={payslip}
            initialOpenSection={openSettingsSection}
            onUpdateSettings={(patch) =>
              setState((prev) => ({
                ...prev,
                settings: { ...prev.settings, ...patch },
              }))
            }
            onUpdateSalaryConfig={handleUpdateSalaryConfig}
            onOpenPayslip={() => handleSetTab('salary')}
            onImportState={(imported) =>
              setState((prev) => ({
                ...prev,
                gridData: imported.gridData || {},
                settings: imported.settings
                  ? { ...prev.settings, ...imported.settings }
                  : prev.settings,
                salaryConfig: imported.salaryConfig
                  ? { ...prev.salaryConfig, ...imported.salaryConfig }
                  : prev.salaryConfig,
                monthlyPayslips: imported.monthlyPayslips || prev.monthlyPayslips,
              }))
            }
            onToast={showToast}
            onTestReminder={() => fireReminderNotification(true)}
          />
        )}
      </main>

      {/* Mobile Bottom Tab Bar (Thumb Zone, <= 15% viewport height) */}
      <nav
        aria-label="Điều hướng chính"
        className="no-print lg:hidden fixed bottom-0 inset-x-0 z-30 bg-white/95 backdrop-blur-md border-t border-slate-200 grid grid-cols-4 h-16 px-1"
      >
        {navItems.map((item) => {
          const Icon = item.icon;
          const active = state.activeTab === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => handleSetTab(item.id)}
              className={`flex flex-col items-center justify-center gap-0.5 min-h-[44px] transition-colors ${
                active ? 'text-slate-900 font-bold' : 'text-slate-400 hover:text-slate-700 font-medium'
              }`}
            >
              <Icon className="w-5 h-5" />
              <span className="text-[10px] leading-none whitespace-nowrap">{item.label}</span>
            </button>
          );
        })}
      </nav>

      {/* Offline Connectivity Banner */}
      <OfflineIndicator />

      {/* Toast Notification */}
      {toastMsg && (
        <div className="no-print pointer-events-none fixed top-5 left-1/2 -translate-x-1/2 z-50">
          <div className="px-4 py-2.5 rounded-xl bg-slate-900 text-white text-xs font-semibold shadow-lg whitespace-nowrap">
            {toastMsg}
          </div>
        </div>
      )}
    </div>
  );
}
