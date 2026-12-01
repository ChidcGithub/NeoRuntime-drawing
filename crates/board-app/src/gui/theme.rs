// NeoUI（WinUI / Fluent）主题与排版：深/浅两个主题槽、触摸间距和 Segoe UI 字体。
//
// 颜色、形状与密度全部来自 NeoUI 的 WinUI 预设；本文件只负责应用时机：
// 启动时安装一次字体并写入两个主题槽，宿主 theme.seed 时只重生成颜色。
use egui::{Color32, Context, FontId, TextStyle, Vec2};
use egui_surface::theme::ThemeMode;
use egui_surface::typography::{FontFamilies, TypeScale};

/// 非工具栏控件的统一尺寸：30pt 高，桌面/多媒体窗口都保持紧凑。
/// 工具栏本身保持原有 44pt 触控尺寸，不随此值变化。
pub(crate) const CONTROL_HEIGHT: f32 = 30.0;
/// 文字按钮的最小宽度：两倍控件高度，短标签也能形成整齐列。
pub(crate) const CONTROL_MIN_WIDTH: f32 = 60.0;
/// 30pt 控件的紧凑内边距。
pub(crate) const CONTROL_PADDING: Vec2 = Vec2::new(10.0, 4.0);
/// 控件之间的紧凑间隙。
pub(crate) const CONTROL_GAP: f32 = 4.0;
/// 全部控件、菜单、面板统一圆角。
pub(crate) const CONTROL_RADIUS: u8 = 5;

/// 单个主题槽的预设：宿主给定种子色时用 from_seed 动态生成，否则用 WinUI 预设。
/// 密度沿用 Comfortable 的紧凑行距，命中高度统一覆盖为 44pt。
pub(super) fn themed_preset(mode: ThemeMode, seed: Option<Color32>) -> neo_ui_adapter::NeoStyle {
    let base = match seed {
        Some(seed) => neo_ui_adapter::NeoStyle::from_seed(seed, mode),
        None => neo_ui_adapter::NeoStyle::new(mode),
    };
    base.with_density(neo_ui_adapter::Density::Comfortable)
        .with_distance(1.2)
}

/// 把内置 WinUI 预设应用到深/浅两个主题槽（跟随系统明暗）。
pub(crate) fn apply_neoui_themes(ctx: &Context) {
    apply_theme_seed(ctx, None);
}

/// 动态取色：把种子色应用到深/浅两个主题槽（跟随系统明暗），密度与触摸距离
/// 不变；None 恢复内置 WinUI 预设。
pub(crate) fn apply_theme_seed(ctx: &Context, seed: Option<Color32>) {
    for (slot, mode) in [
        (egui::Theme::Dark, ThemeMode::Dark),
        (egui::Theme::Light, ThemeMode::Light),
    ] {
        let preset = themed_preset(mode, seed);
        ctx.style_mut_of(slot, |style| {
            preset.apply_to(style);
            // 非工具栏控件统一为 30pt 高、4pt 间隙、5pt 圆角；
            // window_margin 仍取 Comfortable × 1.2，面板边框不额外放大。
            style.spacing.interact_size = Vec2::new(CONTROL_MIN_WIDTH, CONTROL_HEIGHT);
            style.spacing.button_padding = CONTROL_PADDING;
            style.spacing.item_spacing = Vec2::splat(CONTROL_GAP);
            let radius = egui::CornerRadius::same(CONTROL_RADIUS);
            for widget in [
                &mut style.visuals.widgets.inactive,
                &mut style.visuals.widgets.hovered,
                &mut style.visuals.widgets.active,
                &mut style.visuals.widgets.open,
                &mut style.visuals.widgets.noninteractive,
            ] {
                widget.corner_radius = radius;
            }
            style.visuals.window_corner_radius = radius;
            style.visuals.menu_corner_radius = radius;
        });
    }
    ctx.request_repaint();
}

/// 安装 NeoUI 的 Windows 排版字体：Segoe UI 常规/半粗体 + 有界中文回退。
/// 只注册命名族与最低优先级回退，不替换 egui 默认字体或调用方字体。
pub(super) fn install_neoui_fonts(ctx: &Context) -> FontFamilies {
    let report = neo_ui_adapter::install_windows_segoe_ui(ctx);
    let families = report.families.clone();
    if let Err(error) = neo_ui_adapter::install_windows_cjk_fallback_in(
        ctx,
        &[families.regular.clone(), families.semibold.clone()],
    ) {
        eprintln!("NeoUI 中文字体回退不可用：{error}");
    }
    families
}

/// 应用 WinUI 排版：NeoUI 的 26 个命名角色 + 内置样式映射。
/// Body/Button 取参考稿的 14px，Small 取 12px，Heading 取 20px 半粗体
/// （工具窗口标题/分组标题，不占用页面大标题的 28-60px 档）。
pub(super) fn apply_neoui_typography(ctx: &Context, families: &FontFamilies) {
    TypeScale::new(families.clone()).apply(ctx);
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            style.text_styles.insert(
                TextStyle::Heading,
                FontId::new(20.0, families.semibold.clone()),
            );
            style
                .text_styles
                .insert(TextStyle::Body, FontId::new(14.0, families.regular.clone()));
            style.text_styles.insert(
                TextStyle::Button,
                FontId::new(14.0, families.medium.clone()),
            );
            style.text_styles.insert(
                TextStyle::Small,
                FontId::new(12.0, families.regular.clone()),
            );
            style.text_styles.insert(
                TextStyle::Monospace,
                FontId::new(12.5, families.monospace.clone()),
            );
        });
    }
}
