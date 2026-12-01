// NeoUI 集成：WinUI 双主题、触摸尺寸与 Segoe UI 排版的回归钉点。
#[test]
fn neoui_winui_theme_applies_to_both_slots_with_touch_sizing() {
    let ctx = egui::Context::default();
    super::apply_neoui_themes(&ctx);
    // 深色槽（默认激活）：非工具栏控件 = 30pt 高、10×4 内边距、4pt 间隙、5pt 圆角。
    // NeoUI 2026-12-01 WinUI parity：画布 #111111、模态 #2B2B2B。
    let dark = ctx.global_style();
    assert!(
        (dark.spacing.interact_size.y - 30.0).abs() < 0.01,
        "interact_size = {:?}",
        dark.spacing.interact_size
    );
    assert!(
        (dark.spacing.button_padding.x - 10.0).abs() < 0.01,
        "button_padding = {:?}",
        dark.spacing.button_padding
    );
    assert!((dark.spacing.item_spacing.x - 4.0).abs() < 0.01);
    assert_eq!(
        dark.visuals.panel_fill,
        egui::Color32::from_rgb(0x11, 0x11, 0x11),
        "深色画布应是 WinUI #111111"
    );
    assert_eq!(
        dark.visuals.window_fill,
        egui::Color32::from_rgb(0x2B, 0x2B, 0x2B),
        "深色模态面应是 WinUI #2B2B2B"
    );
    assert_eq!(dark.visuals.window_corner_radius.nw, 5);
    assert_eq!(dark.visuals.menu_corner_radius.nw, 5);
    assert_eq!(dark.visuals.widgets.inactive.corner_radius.nw, 5);
    assert_eq!(
        dark.visuals.text_edit_bg_color(),
        egui::Color32::from_rgb(0x1A, 0x1A, 0x1A),
        "输入框应使用 WinUI 最低层容器"
    );
    // 浅色槽：同一控件尺寸 + WinUI 白色画布。
    ctx.set_theme(egui::Theme::Light);
    let light = ctx.global_style();
    assert!((light.spacing.interact_size.y - 30.0).abs() < 0.01);
    assert_eq!(
        light.visuals.panel_fill,
        egui::Color32::WHITE,
        "浅色画布应是 WinUI #FFFFFF"
    );
    assert_eq!(
        light.visuals.window_fill,
        egui::Color32::WHITE,
        "浅色模态面应是 WinUI #FFFFFF"
    );
    ctx.set_theme(egui::Theme::Dark);
}

#[test]
fn neoui_compact_controls_are_30pt_with_unified_radius() {
    let ctx = egui::Context::default();
    super::apply_neoui_themes(&ctx);
    let style = ctx.global_style();
    assert_eq!(style.spacing.interact_size, Vec2::new(60.0, 30.0));
    assert_eq!(style.spacing.button_padding, Vec2::new(10.0, 4.0));
    assert_eq!(style.spacing.item_spacing, Vec2::splat(4.0));
    assert_eq!(style.visuals.window_corner_radius.nw, 5);
    assert_eq!(style.visuals.menu_corner_radius.nw, 5);
    assert_eq!(style.visuals.widgets.active.corner_radius.nw, 5);
    // 工具栏保持原有 44pt（1920×1080）/等比 4K，不随控件缩小。
    let scale = toolbar_scale(Vec2::new(1920.0, 1080.0), false);
    assert!((40.0 * scale - 44.0).abs() < 0.01);
    let scale_4k = toolbar_scale(Vec2::new(3840.0, 2160.0), false);
    assert!((40.0 * scale_4k - 66.0).abs() < 0.01);
}

#[test]
fn neoui_typography_maps_winui_segoe_roles_and_builtins() {
    use egui::TextStyle;
    use egui_surface::typography::{FontFamilies, TextRole};
    let ctx = egui::Context::default();
    super::theme::apply_neoui_typography(&ctx, &FontFamilies::default());
    for slot in [egui::Theme::Dark, egui::Theme::Light] {
        let style = ctx.style_of(slot);
        assert_eq!(style.text_styles[&TextStyle::Body].size, 14.0);
        assert_eq!(style.text_styles[&TextStyle::Button].size, 14.0);
        assert_eq!(style.text_styles[&TextStyle::Small].size, 12.0);
        assert_eq!(style.text_styles[&TextStyle::Heading].size, 20.0);
        assert_eq!(style.text_styles[&TextRole::Body3.text_style()].size, 16.0);
        assert_eq!(
            style.text_styles[&TextRole::Heading3.text_style()].size,
            36.0
        );
    }
}

#[test]
fn neoui_action_button_hit_target_is_touch_friendly_not_oversized() {
    let ctx = egui::Context::default();
    super::apply_neoui_themes(&ctx);
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let response = egui_surface::actions::ActionButton::primary(
            egui::Id::new("neoui.test.hit"),
            "Test",
        )
        .show(ui);
            // 非工具栏控件：30pt 高，最小 60pt 宽，不回到 44/88 的大控件。
            assert!(
                (response.rect.height() - CONTROL_HEIGHT).abs() < 0.01,
                "命中高度错误: {}",
                response.rect.height()
            );
            assert!(
                response.rect.width() >= CONTROL_MIN_WIDTH - 1.0,
                "命中宽度过窄: {}",
                response.rect.width()
            );
    });
    // 字体纹理增量必须显式丢弃（与 frame 助手一致）。
    output.textures_delta.clear();
}

fn has_rect(shape: &egui::Shape, predicate: &dyn Fn(&egui::epaint::RectShape) -> bool) -> bool {
    match shape {
        egui::Shape::Rect(rect) => predicate(rect),
        egui::Shape::Vec(shapes) => shapes.iter().any(|shape| has_rect(shape, predicate)),
        _ => false,
    }
}

fn has_text(shape: &egui::Shape, text: &str) -> bool {
    match shape {
        egui::Shape::Text(item) => item.galley.text() == text,
        egui::Shape::Vec(shapes) => shapes.iter().any(|shape| has_text(shape, text)),
        _ => false,
    }
}

fn rect_fills(output: &egui::FullOutput) -> Vec<(Vec2, egui::Color32)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(Vec2, egui::Color32)>) {
        match shape {
            egui::Shape::Rect(rect) => out.push((rect.rect.size(), rect.fill)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    output
        .shapes
        .iter()
        .for_each(|shape| walk(&shape.shape, &mut out));
    out
}

#[test]
fn neoui_toolbar_popup_and_brush_swatches_paint_winui_colors() {
    let ctx = egui::Context::default();
    super::apply_neoui_themes(&ctx);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        ctx.style_mut_of(theme, |style| style.animation_time = 0.0);
    }
    let mut app = app();
    open_toolbar_menu(&mut app, &ctx, "画笔");
    let out = board_frame(&mut app, &ctx, vec![]);
    // Flyout surface is WinUI `surface_modal` #2B2B2B in the dark slot.
    let popup_fill = egui::Color32::from_rgb(0x2B, 0x2B, 0x2B);
    assert!(
        out.shapes
            .iter()
            .any(|shape| has_rect(&shape.shape, &|rect| rect.fill == popup_fill)),
        "brush flyout is not painted on the WinUI modal surface: {:?}",
        rect_fills(&out)
    );
    // ColorPickerItem paints a 24x24 swatch in the drawing color itself.
    assert!(
        out.shapes.iter().any(|shape| has_rect(
            &shape.shape,
            &|rect| rect.fill == egui::Color32::RED
                && rect.rect.size() == Vec2::splat(30.0)
        )),
        "WinUI color swatch missing"
    );
}

#[test]
fn neoui_winui_checkbox_and_switch_fit_the_30pt_baseline() {
    use egui_surface::winui::{Checkbox, Switch};
    let ctx = egui::Context::default();
    super::apply_neoui_themes(&ctx);
    let mut checked = false;
    let mut switched = false;
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let checkbox = Checkbox::new(egui::Id::new("neoui.checkbox"), &mut checked, "复选框").show(ui);
        assert!((checkbox.rect.height() - CONTROL_HEIGHT).abs() < 0.01);
        let switch = Switch::new(egui::Id::new("neoui.switch"), &mut switched)
            .label("开关")
            .caption(false)
            .show(ui);
        // WinUI 开关自身是 20pt 轨道 + 12pt 呼吸，行高 32pt。
        assert!((switch.rect.height() - 32.0).abs() < 0.01);
    });
    output.textures_delta.clear();
    assert!(!checked && !switched);
}

#[test]
fn neoui_font_stack_lays_out_chinese_widgets_without_panicking() {
    let ctx = egui::Context::default();
    let families = super::theme::install_neoui_fonts(&ctx);
    super::theme::apply_neoui_typography(&ctx, &families);
    super::apply_neoui_themes(&ctx);
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        ui.heading("板书工具");
        ui.label("中文标签");
        let _ = ui.button("按钮");
    });
    output.textures_delta.clear();
    assert!(
        output
            .shapes
            .iter()
            .any(|shape| has_text(&shape.shape, "中文标签"))
    );
}

#[test]
fn neoui_unsaved_dialog_offers_save_discard_cancel() {
    let mut app = app();
    app.add(ObjectKind::Text {
        position: Point::default(),
        text: "未保存".into(),
        size: 24.0,
        color: Color::default(),
    });
    app.confirm_close = true;
    let ctx = egui::Context::default();
    // WinUI Dialog content is modal and lays out over the whole viewport.
    let first = panel_frame(&mut app, &ctx, vec![]);
    text_position(&first, "有未保存的板书");
    let second = panel_frame(&mut app, &ctx, vec![]);
    text_position(&second, "保存并退出");
    text_position(&second, "丢弃并退出");
    text_position(&second, "取消");
    click_panel_text(&mut app, &ctx, "取消");
    assert!(!app.confirm_close && !app.allow_close);
    app.confirm_close = true;
    click_panel_text(&mut app, &ctx, "丢弃并退出");
    assert!(app.allow_close);
}

// 动态取色接口：theme.seed（Neo -> 子项目）。
#[test]
fn theme_seed_request_recolors_both_slots_and_replies_ok() {
    let mut app = app();
    let ctx = egui::Context::default();
    let out = app.handle_theme_seed(
        &ctx,
        Request::new("neo:theme1", "theme.seed", serde_json::json!({"seed": "#7C4DFF"})).unwrap(),
    );
    let seed = egui::Color32::from_rgb(0x7C, 0x4D, 0xFF);
    // 深色槽：与同种子派生的预设一致（抽样背景与触摸间距）。
    let mut expected_dark = egui::Style::default();
    neo_ui_adapter::NeoStyle::from_seed(seed, neo_ui_adapter::ThemeMode::Dark)
        .with_density(neo_ui_adapter::Density::Comfortable)
        .with_distance(1.2)
        .apply_to(&mut expected_dark);
    let actual = ctx.global_style();
    assert_eq!(actual.visuals.panel_fill, expected_dark.visuals.panel_fill);
    // 种子只换颜色，30pt 控件基线保持不变。
    assert_eq!(actual.spacing.interact_size, egui::Vec2::new(60.0, 30.0));
    assert_eq!(actual.spacing.button_padding, egui::Vec2::new(10.0, 4.0));
    // 浅色槽同种子派生。
    ctx.set_theme(egui::Theme::Light);
    let mut expected_light = egui::Style::default();
    neo_ui_adapter::NeoStyle::from_seed(seed, neo_ui_adapter::ThemeMode::Light)
        .with_density(neo_ui_adapter::Density::Comfortable)
        .with_distance(1.2)
        .apply_to(&mut expected_light);
    assert_eq!(
        ctx.global_style().visuals.panel_fill,
        expected_light.visuals.panel_fill
    );
    ctx.set_theme(egui::Theme::Dark);
    // 出站响应 ok，回显规范化种子（直调路径断言返回值）。
    let response = out
        .iter()
        .find_map(|m| match m {
            Message::Response(r) if r.id == "neo:theme1" => Some(r.clone()),
            _ => None,
        })
        .expect("应有 theme.seed 成功响应");
    assert!(response.ok);
    assert_eq!(response.result.as_ref().unwrap()["seed"], "#7c4dff");
    assert_eq!(response.result.as_ref().unwrap()["mode"], "both");
}

#[test]
fn theme_seed_rejects_bad_params_and_lifecycle_without_recoloring() {
    let mut app = app();
    let ctx = egui::Context::default();
    let before_fill = ctx.global_style().visuals.panel_fill;
    let cases = [
        ("neo:bad1", serde_json::json!({"seed": "#12G45Z"})),
        ("neo:bad2", serde_json::json!({"seed": "12345"})),
        ("neo:bad3", serde_json::json!({"seed": 42})),
        ("neo:bad4", serde_json::json!({})),
        ("neo:bad5", serde_json::json!("7C4DFF")),
    ];
    for (id, params) in cases {
        let out = app.handle_theme_seed(&ctx, Request::new(id, "theme.seed", params).unwrap());
        let response = out
            .iter()
            .find_map(|m| match m {
                Message::Response(r) if r.id == id => Some(r.clone()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{id} 应有响应"));
        assert!(!response.ok, "{id}");
        assert_eq!(
            response.error.as_ref().unwrap().code.as_str(),
            "invalid_params",
            "{id}",
        );
    }
    assert_eq!(
        ctx.global_style().visuals.panel_fill,
        before_fill,
        "失败不改主题",
    );
    // 未配置会话：not_configured（与文档会话同一门控）。
    let session = Session::new(AppMode::Blackboard.kind());
    let mut fresh =
        BoardApp::new(AppMode::Blackboard, session, false, None, Default::default());
    let out = fresh.handle_theme_seed(
        &ctx,
        Request::new("neo:bad6", "theme.seed", serde_json::json!({"seed": "#7C4DFF"})).unwrap(),
    );
    let response = out
        .iter()
        .find_map(|m| match m {
            Message::Response(r) if r.id == "neo:bad6" => Some(r.clone()),
            _ => None,
        })
        .expect("未配置也应有响应");
    assert!(!response.ok);
    assert_eq!(response.error.as_ref().unwrap().code.as_str(), "not_configured");
}
