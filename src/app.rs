use crate::components::attendance_grid::AttendanceGrid;
use crate::components::icons::{IconCalendar, IconChart, IconDollar, IconSettings};
use crate::components::payslip_view::PayslipView;
use crate::components::settings_view::{SettingsSectionId, SettingsView};
use crate::components::stats_view::StatsView;
use crate::types::{ReminderDays, TabId};
use crate::utils::salary::calculate_payslip;
use crate::utils::storage::{
    get_month_totals, load_state, now_hhmm, save_state, send_browser_notification, today_str,
};
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn App() -> impl IntoView {
    let state = RwSignal::new(load_state());
    let open_settings_section = RwSignal::new(Option::<SettingsSectionId>::None);
    let toast_msg = RwSignal::new(Option::<String>::None);
    let toast_timer = StoredValue::new_local(Option::<TimeoutHandle>::None);
    let last_reminded = StoredValue::new_local(String::new());

    let show_toast = Callback::new(move |msg: String| {
        toast_timer.update_value(|slot| {
            if let Some(h) = slot.take() {
                h.clear();
            }
        });
        toast_msg.set(Some(msg));
        if let Ok(handle) = set_timeout_with_handle(
            move || toast_msg.set(None),
            Duration::from_millis(2500),
        ) {
            toast_timer.set_value(Some(handle));
        }
    });

    Effect::new(move |_| {
        let st = state.get();
        save_state(&st);
    });

    let fire_reminder = Callback::new(move |is_test: bool| {
        let title = "Nhắc chấm công hôm nay";
        let body = if is_test {
            "Thông báo nhắc chấm công đang hoạt động!"
        } else {
            "Đừng quên tích ngày công và tăng ca hôm nay nhé."
        };
        send_browser_notification(title, body);
        show_toast.run(body.to_string());
    });

    let interval_handle = set_interval_with_handle(
        move || {
            let st = state.get_untracked();
            if !st.settings.reminder_enabled {
                return;
            }
            let (hhmm, wd) = now_hhmm();
            if st.settings.reminder_days == ReminderDays::Workdays && wd == 0 {
                return;
            }
            let key = format!("{}_{}", today_str(), hhmm);
            if hhmm == st.settings.reminder_time && last_reminded.get_value() != key {
                last_reminded.set_value(key);
                fire_reminder.run(false);
            }
        },
        Duration::from_secs(15),
    );
    on_cleanup(move || {
        if let Ok(h) = interval_handle {
            h.clear();
        }
    });

    let totals = Memo::new(move |_| {
        let st = state.get();
        get_month_totals(&st.grid_data, &st.current_month)
    });

    let payslip = Memo::new(move |_| {
        let st = state.get();
        let t = totals.get();
        calculate_payslip(
            &t,
            &st.salary_config,
            st.monthly_payslips.get(&st.current_month),
        )
    });

    let set_tab = move |tab: TabId| {
        open_settings_section.set(None);
        state.update(|s| s.active_tab = tab);
    };

    let open_salary_settings = Callback::new(move |_: ()| {
        open_settings_section.set(Some(SettingsSectionId::Salary));
        state.update(|s| s.active_tab = TabId::Settings);
    });

    let handle_quick_tick_today = move |_| {
        let today = today_str();
        let month: String = today.chars().take(7).collect();
        state.update(|s| {
            let cell = s.grid_data.entry(today).or_default();
            cell.work = "1".to_string();
            s.current_month = month;
            s.active_tab = TabId::Grid;
        });
        show_toast.run("Đã chấm 1 công cho hôm nay".to_string());
    };

    let test_reminder = Callback::new(move |_: ()| fire_reminder.run(true));

    view! {
        <div class="app-shell">
            <div class="ambient-backdrop" aria-hidden="true">
                <div class="ambient-orb ambient-orb-1"></div>
                <div class="ambient-orb ambient-orb-2"></div>
            </div>

            <header class="top-nav no-print">
                <div class="top-nav-inner">
                    <button
                        type="button"
                        class="brand-wordmark"
                        on:click=move |_| set_tab(TabId::Grid)
                    >
                        "Chấm Công Cá Nhân"
                    </button>

                    <nav class="desktop-nav-links" aria-label="Điều hướng chính">
                        <button
                            type="button"
                            class=move || if state.get().active_tab == TabId::Grid { "desktop-nav-link is-active" } else { "desktop-nav-link" }
                            on:click=move |_| set_tab(TabId::Grid)
                        >
                            "Bảng công"
                        </button>
                        <button
                            type="button"
                            class=move || if state.get().active_tab == TabId::Salary { "desktop-nav-link is-active" } else { "desktop-nav-link" }
                            on:click=move |_| set_tab(TabId::Salary)
                        >
                            "Tính lương"
                        </button>
                        <button
                            type="button"
                            class=move || if state.get().active_tab == TabId::Stats { "desktop-nav-link is-active" } else { "desktop-nav-link" }
                            on:click=move |_| set_tab(TabId::Stats)
                        >
                            "Thống kê"
                        </button>
                        <button
                            type="button"
                            class=move || if state.get().active_tab == TabId::Settings { "desktop-nav-link is-active" } else { "desktop-nav-link" }
                            on:click=move |_| set_tab(TabId::Settings)
                        >
                            "Cài đặt"
                        </button>
                    </nav>

                    <button
                        type="button"
                        class="primary-glass-cta"
                        on:click=handle_quick_tick_today
                    >
                        "Chấm 1 công hôm nay"
                    </button>
                </div>
            </header>

            <main class="app-main">
                <Show when=move || state.get().active_tab == TabId::Grid>
                    <AttendanceGrid state=state totals=totals on_toast=show_toast />
                </Show>

                <Show when=move || state.get().active_tab == TabId::Salary>
                    <PayslipView
                        state=state
                        totals=totals
                        payslip=payslip
                        on_open_salary_settings=open_salary_settings
                        on_toast=show_toast
                    />
                </Show>

                <Show when=move || state.get().active_tab == TabId::Stats>
                    <StatsView state=state totals=totals payslip=payslip />
                </Show>

                <Show when=move || state.get().active_tab == TabId::Settings>
                    <SettingsView
                        state=state
                        totals=totals
                        payslip=payslip
                        open_section=open_settings_section
                        on_toast=show_toast
                        on_test_reminder=test_reminder
                    />
                </Show>
            </main>

            <nav class="mobile-dock no-print" aria-label="Điều hướng chính">
                <button
                    type="button"
                    class=move || if state.get().active_tab == TabId::Grid { "mobile-dock-btn is-active" } else { "mobile-dock-btn" }
                    on:click=move |_| set_tab(TabId::Grid)
                >
                    <IconCalendar />
                    <span class="mobile-dock-label">"Bảng công"</span>
                </button>
                <button
                    type="button"
                    class=move || if state.get().active_tab == TabId::Salary { "mobile-dock-btn is-active" } else { "mobile-dock-btn" }
                    on:click=move |_| set_tab(TabId::Salary)
                >
                    <IconDollar />
                    <span class="mobile-dock-label">"Tính lương"</span>
                </button>
                <button
                    type="button"
                    class=move || if state.get().active_tab == TabId::Stats { "mobile-dock-btn is-active" } else { "mobile-dock-btn" }
                    on:click=move |_| set_tab(TabId::Stats)
                >
                    <IconChart />
                    <span class="mobile-dock-label">"Thống kê"</span>
                </button>
                <button
                    type="button"
                    class=move || if state.get().active_tab == TabId::Settings { "mobile-dock-btn is-active" } else { "mobile-dock-btn" }
                    on:click=move |_| set_tab(TabId::Settings)
                >
                    <IconSettings />
                    <span class="mobile-dock-label">"Cài đặt"</span>
                </button>
            </nav>

            <Show when=move || toast_msg.get().is_some()>
                <div class="toast-wrap no-print">
                    <div class="toast-glass">
                        {move || toast_msg.get().unwrap_or_default()}
                    </div>
                </div>
            </Show>
        </div>
    }
}
