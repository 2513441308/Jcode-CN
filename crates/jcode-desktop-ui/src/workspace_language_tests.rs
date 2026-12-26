use super::*;
use crate::ui_actions::OpenSettings;

#[gpui::test]
fn settings_language_rows_switch_language_and_refresh(cx: &mut gpui::TestAppContext) {
    let _guard = crate::i18n::test_language_lock();
    let original = crate::i18n::active_language();
    crate::i18n::set_language(crate::config::Language::English);
    let (_workspace, vcx) = cx.add_window_view(|_, cx| {
        let mut workspace = Workspace::for_test(learning::Coach::new(), cx);
        workspace.sidebar_view = SidebarView::Settings;
        workspace
    });
    vcx.run_until_parked();
    let zh = vcx.debug_bounds("settings-language-zh-cn").unwrap();
    vcx.simulate_click(zh.center(), gpui::Modifiers::default());
    vcx.run_until_parked();
    assert_eq!(
        crate::i18n::active_language(),
        crate::config::Language::ZhCn
    );
    assert_eq!(crate::i18n::tr("Settings"), "设置");
    let en = vcx.debug_bounds("settings-language-english").unwrap();
    vcx.simulate_click(en.center(), gpui::Modifiers::default());
    vcx.run_until_parked();
    assert_eq!(
        crate::i18n::active_language(),
        crate::config::Language::English
    );
    crate::i18n::set_language(original);
}

#[gpui::test]
fn language_rows_are_visible_in_single_panel_settings(cx: &mut gpui::TestAppContext) {
    let _guard = crate::i18n::test_language_lock();
    let original = crate::i18n::active_language();
    crate::i18n::set_language(crate::config::Language::English);
    let (workspace, vcx) = cx.add_window_view(|_, cx| {
        let mut workspace = Workspace::for_test(learning::Coach::new(), cx);
        workspace.single_panel = true;
        workspace.open_startup_draft(cx);
        workspace
    });
    vcx.run_until_parked();
    vcx.update(|window, cx| {
        workspace.update(cx, |w, cx| w.focus_active(window, cx));
        window.dispatch_action(Box::new(OpenSettings), cx);
    });
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("settings-language-zh-cn").is_some());
    crate::i18n::set_language(original);
}
