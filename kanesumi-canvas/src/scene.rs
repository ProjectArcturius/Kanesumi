use std::sync::Arc;

use kanesumi_core::color::Color;
use kanesumi_core::geometry::{CornerRadius, Point, Rect};
use kanesumi_core::typography::TextStyle;

use crate::text::TextOverflow;

/// 文本对齐。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

/// 富文本片段：一段连续文字 + 自己的样式与颜色。
///
/// 同一段落内多个 run 连续排版；换行、对齐、行高由 `layout_rich_text` 统一处理。
/// `link` 是应用层给的链接 id（命中后原样回传），不是 URL；URL 由应用自己映射。
/// 一个富文本片段：文字 + 样式 + 颜色 + 行内装饰。
///
/// 装饰字段默认全关，构造用 `new` + 链式 `with_*`。`#[non_exhaustive]` 是刻意的：
/// 行内样式还会长（上标 / 下标 / 小型大写已排队），下游必须走构造函数，加字段才不
/// 变成一次全仓返工（与 `SceneCommand` 同一理由，参 `docs/API_STABILITY.md` §三）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TextRun {
    pub text: String,
    pub style: TextStyle,
    pub color: Color,
    /// 整段带下划线（链接另由 `with_link` 自动置位）。
    pub underline: bool,
    pub link: Option<u32>,
    /// 斜体：字体栈有真斜体面就用真面，没有则由排版层合成斜切（斜率登记 T50）。
    pub italic: bool,
    /// 删除线：线位取字体 strikeout 度量，与下划线共用同一条粗细曲线。
    pub strikethrough: bool,
    /// 背景高亮：按视觉行逐行画底色，跨行自动断开。
    pub highlight: Option<Color>,
    /// 行内代码：等宽字体链 + 浅底色 + 左右内衬（T52），基线与其他 run 对齐。
    pub code: bool,
}

impl TextRun {
    pub fn new(text: impl Into<String>, style: TextStyle, color: Color) -> Self {
        Self {
            text: text.into(),
            style,
            color,
            underline: false,
            link: None,
            italic: false,
            strikethrough: false,
            highlight: None,
            code: false,
        }
    }

    pub fn with_underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    /// 标记为链接片段：默认带下划线，点击命中后回传 `id`。
    pub fn with_link(mut self, id: u32) -> Self {
        self.link = Some(id);
        self.underline = true;
        self
    }

    /// 斜体（真字面优先，缺面合成斜切）。
    pub fn with_italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    /// 删除线。
    pub fn with_strikethrough(mut self, strikethrough: bool) -> Self {
        self.strikethrough = strikethrough;
        self
    }

    /// 背景高亮色。颜色由调用方给（主题令牌或强调色的低透明档），排版层不改它的取值。
    pub fn with_highlight(mut self, color: Color) -> Self {
        self.highlight = Some(color);
        self
    }

    /// 行内代码：等宽字体链 + 浅底色 + 内衬，基线与其他文字对齐。
    pub fn with_code(mut self, code: bool) -> Self {
        self.code = code;
        self
    }
}

/// 场景绘制命令 —— 状态驱动渲染的产物（参 PLAN.md §4-1）。
/// 外壳（Linux Wayland+wgpu）按序光栅化：后画的命令叠在前者之上（painter's algorithm）。
///
/// `#[non_exhaustive]`：**这个枚举一定会长**（已排队的 `fill_path`：任意路径填充，对标
/// tiny-skia `edge_builder` + `scan`，参 `docs/CANVAS_PLAN.md`）。不加的话，下游任何一处
/// 穷举 `match` 都会在下次加图元时编译失败 —— 而那时 Kanesumi 已在 settings / librarian /
/// launcher 里落地，一次加图元就变成三处应用返工。下游写法：`match` 末尾加
/// `_ => {}`（或直接用 `matches!` / `if let`），参 `docs/API_STABILITY.md` §三。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum SceneCommand {
    /// 纯色填充矩形。纯色、无渐变 —— 出处是 `KANESUMI_DESIGN.md` §Ⅲ.1 铁律 6
    /// （「无 ripple、无渐变、无阴影」，L102）与 L77（「颜色一律纯色无渐变；状态色硬切换」）。
    /// ⚠ 旧注释写「参 SD §II」是**错误溯源**：`compositor/docs/SD.md` 全文不含「渐变」二字
    /// （§II 讲的是空间结构 Top Bar / Dock / Launchpad）。2026-09-22 复核时更正。
    /// `corner_radius` 为圆角（0 = 直角）。
    FillRect {
        color: Color,
        rect: Rect,
        corner_radius: f32,
    },
    /// 矩形描边（边框 / 焦点环）。
    StrokeRect {
        color: Color,
        rect: Rect,
        thickness: f32,
        corner_radius: f32,
    },
    /// 文本：内容 + 文本框 + 样式。排版（换行）由 `TextEngine::layout` 统一，外壳据此光栅化。
    Text {
        content: String,
        rect: Rect,
        color: Color,
        style: TextStyle,
        align: TextAlign,
        wrap: bool,
        max_lines: Option<usize>,
        overflow: TextOverflow,
    },
    /// 富文本：同段落内多个 run 各自带样式与颜色。
    /// 排版（换行 / 行高 / 对齐 / 省略）由 `layout_rich_text` 统一，外壳据此光栅化。
    RichText {
        runs: Vec<TextRun>,
        rect: Rect,
        align: TextAlign,
        wrap: bool,
        max_lines: Option<usize>,
        overflow: TextOverflow,
    },
    /// 圆弧（ProgressRing）。角度为度数，0° = 正上，顺时针；`start_deg != end_deg` 为弧。
    Arc {
        center: Point,
        radius: f32,
        thickness: f32,
        color: Color,
        start_deg: f32,
        end_deg: f32,
    },
    /// 压入裁剪矩形。嵌套裁剪取交集，空交集保持为空，不得退化成“无裁剪”。
    PushClip { rect: Rect },
    /// 弹出一层裁剪。与 `PushClip` 必须成对。
    PopClip,
    /// 位图（SVG 光栅化的图标等）。`rgba` 为直通 RGBA（非预乘），`width`/`height` 为像素；
    /// `rect` 为绘制目标（逻辑坐标）；`tint` 为染色（None = 原色，Some = 用指定色替换非透明像素）；
    /// `opacity` 为整体不透明度乘子（0..=1，默认 1）—— 在 tint 语义之上再乘，供图标随
    /// 视觉树整体淡入淡出（Launcher 升起时 Dock 图标渐隐，参 R2 报告）。
    /// `rgba` 用 `Arc<[u8]>` 共享 —— clone 零拷贝（每帧 Scene 构建不再深拷贝位图）。
    Image {
        rgba: Arc<[u8]>,
        width: u32,
        height: u32,
        rect: Rect,
        tint: Option<Color>,
        opacity: f32,
    },
    /// 填充三角形 —— Metro 自绘几何 glyph 的最小原语（chevron/箭头/收合指示等）。
    /// 参 docs/VISUAL_ISSUES.md V7：Kanesumi 不假设 Fluent/Segoe MDL2 字体存在，
    /// 常用几何 glyph（▼/▶/×/+）由 canvas 侧自绘，不占 codepoint。
    Triangle {
        p0: Point,
        p1: Point,
        p2: Point,
        color: Color,
    },
    /// 软投影 —— 圆角矩形按有符号距离做平滑衰减（不是模糊贴图，故与缩放无关、
    /// 无中间纹理、CPU / GPU 同公式）。
    ///
    /// `rect` 是**投影体本身**（调用方已按光源方向偏移），`blur` 是边缘过渡总宽（逻辑 px，
    /// 内侧/外侧各占一半），`color` 带 alpha。层级见 `kanesumi_canvas::elevation::Elevation`。
    ///
    /// 为什么现在有阴影（推翻了 `KANESUMI_DESIGN.md` §Ⅲ.1 铁律 6 的「无阴影」）：
    /// 2026-11-30 用户要求对齐 GTK/Qt/Kirigami Gallery 的成熟观感并参考 WinUI 投影 ——
    /// 弹层与对话框需要与背景拉开层次，纯色阶不足（暗色下 surface 与 background 只差一档）。
    Shadow {
        rect: Rect,
        corner_radius: f32,
        blur: f32,
        color: Color,
    },
    /// Reveal 边框光：只画边框带（向内厚度 `thickness`），光由每帧的
    /// [`crate::reveal::RevealLight`] 决定 —— **光源参数不在命令里**（任务书 §三-1）。
    /// `base_color` 是暗/亮主题的 Reveal 底色（透明 = 只画光），`light_color` 是锥色。
    RevealBorder {
        rect: Rect,
        corner_radius: f32,
        thickness: f32,
        base_color: Color,
        light_color: Color,
    },
    /// Reveal 悬停光：照亮控件底。矩形内按圆角 SDF 覆盖率 × 聚光强度叠光。
    RevealFill {
        rect: Rect,
        corner_radius: f32,
        base_color: Color,
        light_color: Color,
    },
    /// 压入一层**等比缩放**（以 `origin` 为中心）。只影响光栅化，不影响布局与命中
    /// （COMPOSITION 契约 12）。嵌套的 `PushScale` 逐层复合。
    ///
    /// 用途：没有合成图层的合成器（KWin / Mutter / sway）上，页面「钻取」转场在主画面里
    /// 播缩放（2026-12-09 用户裁定：Win10 的钻取是缩放，不是上滑）。参 `docs/ANIMATION_SPEC`
    /// §Ⅴ「DrillIn」。
    PushScale { scale: f32, origin: Point },
    /// 弹出一层缩放。与 `PushScale` 必须成对。
    PopScale,
}

/// 一帧场景 —— App / 控件的渲染产物，由 harness 外壳光栅化。
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Scene {
    pub commands: Vec<SceneCommand>,
}

impl SceneCommand {
    /// 本命令可能改动的像素范围（逻辑坐标，已含 1 px 抗锯齿外扩）；`PopClip` 等不画像素的命令为 `None`。
    ///
    /// 用途：元素树按节点**实际画出**的范围记损伤，而不是节点矩形。宿主型控件（NavigationView
    /// 整窗大，只在侧栏画项）旧做法悬停一次就整窗重画（2026-12-08 KWin 真机悬停 dmg 90~100%）。
    /// 文本两种越界策略都裁进 `rect`，故文本取 `rect`；裁剪不收窄（偏保守，只会多报）。
    pub fn bounds(&self) -> Option<Rect> {
        const AA: f32 = 1.0;
        let r = match self {
            SceneCommand::FillRect { rect, .. }
            | SceneCommand::Text { rect, .. }
            | SceneCommand::RichText { rect, .. }
            | SceneCommand::Image { rect, .. }
            | SceneCommand::RevealFill { rect, .. } => *rect,
            SceneCommand::StrokeRect { rect, thickness, .. }
            | SceneCommand::RevealBorder { rect, thickness, .. } => {
                let t = thickness.max(0.0);
                Rect::new(rect.origin.x - t, rect.origin.y - t, rect.size.width + 2.0 * t, rect.size.height + 2.0 * t)
            }
            SceneCommand::Shadow { rect, blur, .. } => {
                let b = blur.max(0.0);
                Rect::new(rect.origin.x - b, rect.origin.y - b, rect.size.width + 2.0 * b, rect.size.height + 2.0 * b)
            }
            SceneCommand::Arc { center, radius, thickness, .. } => {
                let e = radius + thickness.max(0.0);
                Rect::new(center.x - e, center.y - e, 2.0 * e, 2.0 * e)
            }
            SceneCommand::Triangle { p0, p1, p2, .. } => {
                let x0 = p0.x.min(p1.x).min(p2.x);
                let y0 = p0.y.min(p1.y).min(p2.y);
                let x1 = p0.x.max(p1.x).max(p2.x);
                let y1 = p0.y.max(p1.y).max(p2.y);
                Rect::new(x0, y0, x1 - x0, y1 - y0)
            }
            SceneCommand::PushClip { .. }
            | SceneCommand::PopClip
            | SceneCommand::PushScale { .. }
            | SceneCommand::PopScale => return None,
        };
        let finite = [r.origin.x, r.origin.y, r.size.width, r.size.height].iter().all(|v| v.is_finite());
        if !finite || r.size.width <= 0.0 || r.size.height <= 0.0 {
            return None;
        }
        Some(Rect::new(r.origin.x - AA, r.origin.y - AA, r.size.width + 2.0 * AA, r.size.height + 2.0 * AA))
    }
}

impl SceneCommand {
    /// 整体平移 `(dx, dy)` 并把不透明度乘以 `alpha`（0..=1）。
    ///
    /// 用途：没有合成图层的合成器（KWin / Mutter / sway）上，元素树把转场改在主画面里播
    /// —— 子树命令逐条变换后拼回主场景。透明度按图元各自相乘，不是组不透明度：互相叠压的
    /// 半透明图元在淡入中途会透出下层（临时口径，登记 CANON_VS_TEMPORARY），Ether 上的
    /// 图层路径仍是整层合成。
    pub fn offset_fade(&mut self, dx: f32, dy: f32, alpha: f32) {
        let alpha = alpha.clamp(0.0, 1.0);
        let mv = |r: &mut Rect| {
            r.origin.x += dx;
            r.origin.y += dy;
        };
        let fade = |c: &mut Color| c.a *= alpha;
        match self {
            SceneCommand::FillRect { rect, color, .. }
            | SceneCommand::StrokeRect { rect, color, .. }
            | SceneCommand::Text { rect, color, .. }
            | SceneCommand::Shadow { rect, color, .. } => {
                mv(rect);
                fade(color);
            }
            SceneCommand::RichText { rect, runs, .. } => {
                mv(rect);
                for run in runs.iter_mut() {
                    fade(&mut run.color);
                }
            }
            SceneCommand::Arc { center, color, .. } => {
                center.x += dx;
                center.y += dy;
                fade(color);
            }
            SceneCommand::PushClip { rect } => mv(rect),
            // 嵌套在移动子树里的缩放层：中心跟着走，缩放比不变。
            SceneCommand::PushScale { origin, .. } => {
                origin.x += dx;
                origin.y += dy;
            }
            SceneCommand::PopClip | SceneCommand::PopScale => {}
            SceneCommand::Image { rect, opacity, .. } => {
                mv(rect);
                *opacity *= alpha;
            }
            SceneCommand::Triangle { p0, p1, p2, color } => {
                for p in [p0, p1, p2] {
                    p.x += dx;
                    p.y += dy;
                }
                fade(color);
            }
            SceneCommand::RevealBorder { rect, base_color, light_color, .. }
            | SceneCommand::RevealFill { rect, base_color, light_color, .. } => {
                mv(rect);
                fade(base_color);
                fade(light_color);
            }
        }
    }
}

/// 一组命令的像素外接框（见 [`SceneCommand::bounds`]）；一条都不画像素时为 `None`。
pub fn commands_bounds<'a>(commands: impl IntoIterator<Item = &'a SceneCommand>) -> Option<Rect> {
    commands
        .into_iter()
        .filter_map(SceneCommand::bounds)
        .reduce(union_rect)
}

impl Scene {
    /// 空场景（`const` 构造，供 `static` 空场景使用；`#[non_exhaustive]` 后外部不能再写字面量）。
    pub const fn new() -> Self {
        Self { commands: Vec::new() }
    }

    pub fn fill_rect(&mut self, color: Color, rect: Rect) {
        self.commands.push(SceneCommand::FillRect {
            color,
            rect,
            corner_radius: 0.0,
        });
    }

    pub fn fill_rounded_rect(&mut self, color: Color, rect: Rect, corner: CornerRadius) {
        self.commands.push(SceneCommand::FillRect {
            color,
            rect,
            corner_radius: corner.px(rect.size),
        });
    }

    /// 软投影。`rect` 为投影体（调用方负责偏移），`blur` 为过渡总宽（逻辑 px）。
    /// 层级与站点请走 `kanesumi_canvas::elevation::Elevation`，不要在业务里手填数值。
    pub fn shadow(&mut self, color: Color, rect: Rect, corner: CornerRadius, blur: f32) {
        if blur <= 0.0 || color.a <= 0.0 || rect.is_empty() {
            return;
        }
        self.commands.push(SceneCommand::Shadow {
            rect,
            corner_radius: corner.px(rect.size),
            blur,
            color,
        });
    }

    pub fn stroke_rect(&mut self, color: Color, rect: Rect, thickness: f32) {
        self.commands.push(SceneCommand::StrokeRect {
            color,
            rect,
            thickness,
            corner_radius: 0.0,
        });
    }

    pub fn stroke_rounded_rect(
        &mut self,
        color: Color,
        rect: Rect,
        thickness: f32,
        corner: CornerRadius,
    ) {
        self.commands.push(SceneCommand::StrokeRect {
            color,
            rect,
            thickness,
            corner_radius: corner.px(rect.size),
        });
    }

    /// 文本（宽松默认）：按框宽换行，超出高度时最后一行以省略号收束。
    ///
    /// 为什么默认 Ellipsis 而非 Clip（2026-09-22 溢出审计）：本 API 的调用方绝大多数是
    /// **单行标签**（按钮/列表行/导航项/页签/菜单项/应用名）。旧默认 `Clip` 会让超长标签
    /// 被硬裁掉半个字，既无省略号也无提示 —— 这是 Kanesumi「文字溢出机制不成熟」的直接来源。
    /// Ellipsis 对「装得下」的文本零影响；装不下时给出可读收束。需要**明确裁切**（正文/段落）
    /// 用 [`Scene::paragraph`]；需要**单行不换行**用 [`Scene::label`]。
    pub fn text(
        &mut self,
        content: String,
        rect: Rect,
        color: Color,
        style: TextStyle,
        align: TextAlign,
    ) {
        self.text_with_options(
            content,
            rect,
            color,
            style,
            align,
            true,
            None,
            TextOverflow::Ellipsis,
        );
    }

    /// 单行标签：不换行，超出宽度以省略号收束。
    ///
    /// 「一行高」的标签框一律用本方法 —— 即便调用方给的框高于一行，也不会换行成两行
    /// （对照 UWP `TextBlock.TextWrapping=NoWrap` + `TextTrimming=CharacterEllipsis`）。
    pub fn label(
        &mut self,
        content: String,
        rect: Rect,
        color: Color,
        style: TextStyle,
        align: TextAlign,
    ) {
        self.text_with_options(
            content,
            rect,
            color,
            style,
            align,
            false,
            Some(1),
            TextOverflow::Ellipsis,
        );
    }

    /// 多行段落：按框宽换行，超出高度直接裁切（正文/说明文字；不加省略号）。
    pub fn paragraph(
        &mut self,
        content: String,
        rect: Rect,
        color: Color,
        style: TextStyle,
        align: TextAlign,
    ) {
        self.text_with_options(
            content,
            rect,
            color,
            style,
            align,
            true,
            None,
            TextOverflow::Clip,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_with_options(
        &mut self,
        content: String,
        rect: Rect,
        color: Color,
        style: TextStyle,
        align: TextAlign,
        wrap: bool,
        max_lines: Option<usize>,
        overflow: TextOverflow,
    ) {
        self.commands.push(SceneCommand::Text {
            content,
            rect: rect.normalized(),
            color,
            style,
            align,
            wrap,
            max_lines,
            overflow,
        });
    }

    /// 富文本段落：多 run 连续排版，按框宽换行；行内对齐统一走 `align`。
    pub fn rich_text(
        &mut self,
        runs: Vec<TextRun>,
        rect: Rect,
        align: TextAlign,
        wrap: bool,
        max_lines: Option<usize>,
        overflow: TextOverflow,
    ) {
        self.commands.push(SceneCommand::RichText {
            runs,
            rect: rect.normalized(),
            align,
            wrap,
            max_lines,
            overflow,
        });
    }

    pub fn arc(
        &mut self,
        center: Point,
        radius: f32,
        thickness: f32,
        color: Color,
        start_deg: f32,
        end_deg: f32,
    ) {
        self.commands.push(SceneCommand::Arc {
            center,
            radius,
            thickness,
            color,
            start_deg,
            end_deg,
        });
    }

    /// 绘制位图（图标等）。`icon` 为已光栅化的直通 RGBA；`rect` 为逻辑目标矩形；
    /// `tint` 为染色（None = 原色）。opacity 默认 1（完全不透明）。
    pub fn image(&mut self, icon: &super::icon::Icon, rect: Rect, tint: Option<Color>) {
        self.image_with_opacity(icon, rect, tint, 1.0);
    }

    /// 绘制位图并指定不透明度乘子（0..=1）。`tint` 语义不变；`opacity` 在 tint 之上再乘，
    /// 用于整体淡入淡出。超范围值夹到 0..=1。
    pub fn image_with_opacity(
        &mut self,
        icon: &super::icon::Icon,
        rect: Rect,
        tint: Option<Color>,
        opacity: f32,
    ) {
        self.commands.push(SceneCommand::Image {
            rgba: icon.rgba.clone(),
            width: icon.width,
            height: icon.height,
            rect,
            tint,
            opacity: opacity.clamp(0.0, 1.0),
        });
    }

    pub fn push_clip(&mut self, rect: Rect) {
        self.commands.push(SceneCommand::PushClip {
            rect: rect.normalized(),
        });
    }

    pub fn pop_clip(&mut self) {
        self.commands.push(SceneCommand::PopClip);
    }

    /// 填充三角形。三点按任意顺序（外壳不做正面/背面区分）。
    pub fn triangle(&mut self, p0: Point, p1: Point, p2: Point, color: Color) {
        self.commands
            .push(SceneCommand::Triangle { p0, p1, p2, color });
    }

    /// Reveal 边框光。`thickness` 为向内的边框带宽度（逻辑 px）。
    pub fn reveal_border(
        &mut self,
        rect: Rect,
        corner: CornerRadius,
        thickness: f32,
        base_color: Color,
        light_color: Color,
    ) {
        if rect.is_empty() || thickness <= 0.0 {
            return;
        }
        self.commands.push(SceneCommand::RevealBorder {
            rect,
            corner_radius: corner.px(rect.size),
            thickness,
            base_color,
            light_color,
        });
    }

    /// Reveal 悬停光（照亮矩形底）。
    pub fn reveal_fill(
        &mut self,
        rect: Rect,
        corner: CornerRadius,
        base_color: Color,
        light_color: Color,
    ) {
        if rect.is_empty() {
            return;
        }
        self.commands.push(SceneCommand::RevealFill {
            rect,
            corner_radius: corner.px(rect.size),
            base_color,
            light_color,
        });
    }

    /// 指针从 `old` 移到 `new` 时，Reveal 需要重画的区域：
    /// `(旧光圈 ∪ 新光圈) ∩ 各 Reveal 命令矩形`（任务书 §三-4）。
    /// 无 Reveal 命令 / 两帧光都关 → `None`（调用方按旧逻辑处理）。
    pub fn reveal_damage(
        &self,
        old: &crate::reveal::RevealLight,
        new: &crate::reveal::RevealLight,
    ) -> Option<Rect> {
        let mut out: Option<Rect> = None;
        for cmd in &self.commands {
            let rect = match cmd {
                SceneCommand::RevealBorder { rect, .. } | SceneCommand::RevealFill { rect, .. } => *rect,
                _ => continue,
            };
            let mut cmd_damage: Option<Rect> = None;
            for light in [old, new] {
                if !light.is_on() {
                    continue;
                }
                let spot = match cmd {
                    SceneCommand::RevealFill { rect, .. } => {
                        // 底光只照指针所在的控件（渲染器同一条 gating）：指针不在矩形内
                        // 就没有光，不必报损伤。
                        if !rect.contains(light.pointer) {
                            continue;
                        }
                        crate::reveal::Spotlight::fill(
                            rect.size,
                            light.outer_angle_scale,
                            light.press,
                        )
                    }
                    _ => crate::reveal::Spotlight::border(),
                };
                if let Some(hit) = spot.bounds(light).intersect(rect) {
                    cmd_damage = Some(cmd_damage.map_or(hit, |a| union_rect(a, hit)));
                }
            }
            if let Some(d) = cmd_damage {
                out = Some(out.map_or(d, |a| union_rect(a, d)));
            }
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// 平移本场景所有命令（面板本地坐标 → 主表面坐标）。子面板（会话菜单/控制面板/
    /// 日历）在本地 (0,0) 布局，合并到主表面时整体平移 offset。参 kanesumi_topbar。
    pub fn translate(&mut self, offset: Point) {
        for cmd in &mut self.commands {
            match cmd {
                SceneCommand::FillRect { rect, .. }
                | SceneCommand::StrokeRect { rect, .. }
                | SceneCommand::Text { rect, .. }
                | SceneCommand::RichText { rect, .. }
                | SceneCommand::Shadow { rect, .. }
                | SceneCommand::RevealBorder { rect, .. }
                | SceneCommand::RevealFill { rect, .. }
                | SceneCommand::PushClip { rect }
                | SceneCommand::Image { rect, .. } => {
                    rect.origin = Point::new(rect.origin.x + offset.x, rect.origin.y + offset.y);
                }
                SceneCommand::Arc { center, .. } => {
                    center.x += offset.x;
                    center.y += offset.y;
                }
                SceneCommand::Triangle { p0, p1, p2, .. } => {
                    p0.x += offset.x;
                    p0.y += offset.y;
                    p1.x += offset.x;
                    p1.y += offset.y;
                    p2.x += offset.x;
                    p2.y += offset.y;
                }
                SceneCommand::PushScale { origin, .. } => {
                    origin.x += offset.x;
                    origin.y += offset.y;
                }
                SceneCommand::PopClip | SceneCommand::PopScale => {}
            }
        }
    }
}

/// 两个矩形的并集（空矩形透明：0 面积不参与并）。
fn union_rect(a: Rect, b: Rect) -> Rect {
    if a.is_empty() {
        return b;
    }
    if b.is_empty() {
        return a;
    }
    let x0 = a.origin.x.min(b.origin.x);
    let y0 = a.origin.y.min(b.origin.y);
    let x1 = a.right().max(b.right());
    let y1 = a.bottom().max(b.bottom());
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_by_default() {
        assert!(Scene::default().is_empty());
    }

    #[test]
    fn fill_rect_appends() {
        let mut scene = Scene::default();
        scene.fill_rect(Color::BLACK, Rect::new(0.0, 0.0, 10.0, 10.0));
        assert_eq!(scene.commands.len(), 1);
        assert!(matches!(scene.commands[0], SceneCommand::FillRect { .. }));
    }

    #[test]
    fn stroke_and_text_append() {
        let mut scene = Scene::default();
        scene.stroke_rect(Color::WHITE, Rect::new(0.0, 0.0, 8.0, 8.0), 1.0);
        scene.text(
            "Ether".into(),
            Rect::new(0.0, 0.0, 40.0, 16.0),
            Color::WHITE,
            TextStyle::new(15.0, 22.0, kanesumi_core::FontWeight::Normal),
            TextAlign::Left,
        );
        assert_eq!(scene.commands.len(), 2);
    }

    /// 溢出默认（2026-09-22 审计 P0-1）：`text()` 是「宽松默认」，超出时收束为省略号；
    /// 旧默认 `Clip` 会把超长标签硬裁掉半个字（全仓仅 1 处曾用 Ellipsis）。
    #[test]
    fn text_defaults_to_ellipsis() {
        let mut scene = Scene::default();
        scene.text(
            "很长的中文标签".into(),
            Rect::new(0.0, 0.0, 40.0, 22.0),
            Color::WHITE,
            TextStyle::new(15.0, 22.0, kanesumi_core::FontWeight::Normal),
            TextAlign::Left,
        );
        assert!(matches!(
            scene.commands[0],
            SceneCommand::Text {
                wrap: true,
                max_lines: None,
                overflow: TextOverflow::Ellipsis,
                ..
            }
        ));
    }

    /// `label()` = 单行不换行 + 省略号；`paragraph()` = 换行 + 裁切。两者靠类型区分意图，
    /// 不靠调用方记得传对三个布尔/枚举参数。
    #[test]
    fn label_and_paragraph_pin_their_policies() {
        let mut scene = Scene::default();
        let style = TextStyle::new(15.0, 22.0, kanesumi_core::FontWeight::Normal);
        scene.label("x".into(), Rect::new(0.0, 0.0, 40.0, 22.0), Color::WHITE, style, TextAlign::Left);
        scene.paragraph("y".into(), Rect::new(0.0, 0.0, 40.0, 44.0), Color::WHITE, style, TextAlign::Left);
        assert!(matches!(
            scene.commands[0],
            SceneCommand::Text {
                wrap: false,
                max_lines: Some(1),
                overflow: TextOverflow::Ellipsis,
                ..
            }
        ));
        assert!(matches!(
            scene.commands[1],
            SceneCommand::Text {
                wrap: true,
                max_lines: None,
                overflow: TextOverflow::Clip,
                ..
            }
        ));
    }

    #[test]
    fn rounded_and_arc_append() {
        let mut scene = Scene::default();
        scene.fill_rounded_rect(
            Color::BLACK,
            Rect::new(0.0, 0.0, 40.0, 20.0),
            CornerRadius::Capsule,
        );
        scene.arc(Point::new(16.0, 16.0), 14.0, 4.0, Color::WHITE, 0.0, 270.0);
        assert!(matches!(
            scene.commands[0],
            SceneCommand::FillRect { corner_radius, .. } if corner_radius == 10.0
        ));
        assert!(matches!(
            scene.commands[1],
            SceneCommand::Arc { end_deg, .. } if end_deg == 270.0
        ));
    }

    #[test]
    fn corner_radius_px_resolves_spec_values() {
        let size = kanesumi_core::geometry::Size::new(40.0, 20.0);
        assert_eq!(CornerRadius::Square.px(size), 0.0);
        assert_eq!(CornerRadius::Slight.px(size), 2.0);
        assert_eq!(CornerRadius::Capsule.px(size), 10.0, "胶囊 = 短边一半");
    }

    #[test]
    fn image_appends_with_tint() {
        use super::super::icon::Icon;
        let mut scene = Scene::default();
        let icon = Icon {
            rgba: vec![0; 16].into(),
            width: 2,
            height: 2,
        };
        scene.image(&icon, Rect::new(0.0, 0.0, 16.0, 16.0), Some(Color::WHITE));
        assert!(matches!(
            scene.commands[0],
            SceneCommand::Image {
                width: 2,
                height: 2,
                tint: Some(_),
                opacity: 1.0,
                ..
            }
        ));
        assert_eq!(scene.commands.len(), 1);
    }

    /// opacity 是额外乘子：`image()` 默认 1.0，`image_with_opacity` 夹到 0..=1。
    #[test]
    fn image_opacity_builder_clamps() {
        use super::super::icon::Icon;
        let icon = Icon {
            rgba: vec![0; 16].into(),
            width: 2,
            height: 2,
        };
        let mut scene = Scene::default();
        scene.image_with_opacity(&icon, Rect::new(0.0, 0.0, 16.0, 16.0), None, 0.5);
        scene.image_with_opacity(&icon, Rect::new(0.0, 0.0, 16.0, 16.0), None, 2.0);
        assert!(matches!(
            scene.commands[0],
            SceneCommand::Image { opacity, .. } if (opacity - 0.5).abs() < f32::EPSILON
        ));
        assert!(matches!(
            scene.commands[1],
            SceneCommand::Image { opacity, .. } if opacity == 1.0
        ));
    }

    #[test]
    fn clip_commands_are_explicit_and_paired() {
        let mut scene = Scene::default();
        scene.push_clip(Rect::new(0.0, 0.0, 10.0, 10.0));
        scene.pop_clip();
        assert!(matches!(scene.commands[0], SceneCommand::PushClip { .. }));
        assert!(matches!(scene.commands[1], SceneCommand::PopClip));
    }

}

#[cfg(test)]
mod reveal_scene_tests {
    use super::*;
    use crate::reveal::RevealLight;

    fn border_scene() -> Scene {
        let mut s = Scene::default();
        s.reveal_border(
            Rect::new(100.0, 100.0, 200.0, 50.0),
            CornerRadius::Square,
            2.0,
            Color::new(0.0, 0.0, 0.0, 0.0),
            Color::WHITE,
        );
        s
    }

    #[test]
    fn reveal_damage_is_old_and_new_circle_intersect_rect() {
        let scene = border_scene();
        let old = RevealLight::at(Point::new(110.0, 120.0));
        let new = RevealLight::at(Point::new(150.0, 120.0));
        let d = scene.reveal_damage(&old, &new).expect("应报损伤");
        // 半径 = 128·tan(16.94532°) + 1 = 40；并集 x 70..190 ∩ 矩形 100..300 → 100..190。
        assert!((d.origin.x - 100.0).abs() < 0.01);
        assert!((d.origin.y - 100.0).abs() < 0.01);
        assert!((d.right() - 190.0).abs() < 0.01, "right {}", d.right());
        assert!((d.bottom() - 150.0).abs() < 0.01);
    }

    #[test]
    fn reveal_damage_is_none_without_commands_or_light() {
        let empty = Scene::default();
        assert!(empty
            .reveal_damage(
                &RevealLight::at(Point::new(10.0, 10.0)),
                &RevealLight::at(Point::new(20.0, 20.0))
            )
            .is_none());
        let scene = border_scene();
        assert!(scene.reveal_damage(&RevealLight::OFF, &RevealLight::OFF).is_none());
    }

    #[test]
    fn reveal_fill_damage_uses_hover_radius() {
        let mut s = Scene::default();
        s.reveal_fill(
            Rect::new(0.0, 0.0, 100.0, 100.0),
            CornerRadius::Square,
            Color::new(0.0, 0.0, 0.0, 0.0),
            Color::WHITE,
        );
        // 悬停光：max(100,100)+12 = 112 → 半径 112, 光圈远大于矩形 → 损伤 = 整个矩形。
        let d = s
            .reveal_damage(
                &RevealLight::at(Point::new(50.0, 50.0)),
                &RevealLight::at(Point::new(50.0, 50.0)),
            )
            .expect("应报损伤");
        assert_eq!(d, Rect::new(0.0, 0.0, 100.0, 100.0));
    }
}
