// spellcheck.rs —— 拼写检查（spellbook + 系统 hunspell 词典）。
//
// 任务 tp-a10：输入框可按控件开启拼写检查，默认关。设计取舍：
// - 词典按 `LC_MESSAGES` / `LANG` 选 `/usr/share/hunspell/<lang>.dic`，缺失回落 `en_US`；
//   仍缺失时返回 [`SpellUnavailable`]，**不 panic、不影响输入**（参 `docs/third_party/ARCHITECTURE.md` §5）。
// - 检查只认拉丁词：CJK / 数字 / 符号一律跳过，避免把中文当错词（任务书「中文不误报」）。
// - 去抖 150 ms，按词缓存对错；文本一变先清旧区间，避免旧下标在新文本上串词。
// - 词典加载是一次性的重量操作（spellbook 文档：几十到几百毫秒），只在首次真正检查时做；
//   控件禁用时连 `SpellCheck` 都不建，保持零开销。

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// 文本变更后等待多久再检查（秒）。任务书 tp-a10 规定 ≤150 ms。
pub const SPELLCHECK_DEBOUNCE_SECS: f64 = 0.150;

/// 系统词典目录（freedesktop / hunspell 约定）。
pub const HUNSPELL_DIR: &str = "/usr/share/hunspell";

/// 词典缺失 / 无法解析时的明确不可用结果。
///
/// 不实现 `std::error::Error`：本仓错误类型目前都走普通结构体，调用方只需 `Display` 与字段。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SpellUnavailable {
    /// 人可读原因（写诊断日志用）。
    pub reason: String,
    /// 实际查过的文件（便于用户知道该装哪个包）。
    pub searched: Vec<PathBuf>,
}

impl SpellUnavailable {
    fn new(reason: impl Into<String>, searched: Vec<PathBuf>) -> Self {
        Self {
            reason: reason.into(),
            searched,
        }
    }
}

impl fmt::Display for SpellUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.reason)?;
        if !self.searched.is_empty() {
            write!(f, "（已查：")?;
            for (i, p) in self.searched.iter().enumerate() {
                if i > 0 {
                    write!(f, "、")?;
                }
                write!(f, "{}", p.display())?;
            }
            write!(f, "）")?;
        }
        Ok(())
    }
}

/// 一个拼写错误区间，**字符下标**（与 `TextField` 一致，CJK 安全）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct SpellIssue {
    /// 起始字符下标（含）。
    pub start: usize,
    /// 结束字符下标（不含）。
    pub end: usize,
}

impl SpellIssue {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

/// 已加载的 hunspell 词典。
#[derive(Clone)]
pub struct SpellChecker {
    dictionary: spellbook::Dictionary,
    language: String,
    aff: PathBuf,
    dic: PathBuf,
}

impl fmt::Debug for SpellChecker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpellChecker")
            .field("language", &self.language)
            .field("aff", &self.aff)
            .field("dic", &self.dic)
            .finish_non_exhaustive()
    }
}

impl SpellChecker {
    /// 从显式 aff / dic 文件加载。第三方应用自带词典时用这个。
    pub fn from_files(
        aff: impl AsRef<Path>,
        dic: impl AsRef<Path>,
    ) -> Result<Self, SpellUnavailable> {
        let aff = aff.as_ref().to_path_buf();
        let dic = dic.as_ref().to_path_buf();
        let aff_text = std::fs::read_to_string(&aff).map_err(|err| {
            SpellUnavailable::new(format!("读不到 aff 文件：{err}"), vec![aff.clone()])
        })?;
        let dic_text = std::fs::read_to_string(&dic).map_err(|err| {
            SpellUnavailable::new(format!("读不到 dic 文件：{err}"), vec![dic.clone()])
        })?;
        let dictionary = spellbook::Dictionary::new(&aff_text, &dic_text).map_err(|err| {
            SpellUnavailable::new(
                format!("词典解析失败：{err}"),
                vec![aff.clone(), dic.clone()],
            )
        })?;
        let language = dic
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();
        Ok(Self {
            dictionary,
            language,
            aff,
            dic,
        })
    }

    /// 从词典目录按语言加载：先精确语言（`en_US`），再基础语言（`en`），最后回落 `en_US`。
    pub fn from_dir(dir: impl AsRef<Path>, lang: &str) -> Result<Self, SpellUnavailable> {
        let dir = dir.as_ref();
        let mut searched = Vec::new();
        for candidate in locale_candidates(lang) {
            let aff = dir.join(format!("{candidate}.aff"));
            let dic = dir.join(format!("{candidate}.dic"));
            searched.push(aff.clone());
            searched.push(dic.clone());
            if aff.is_file() && dic.is_file() {
                return Self::from_files(&aff, &dic);
            }
        }
        Err(SpellUnavailable::new(
            format!("没有可用的 hunspell 词典（语言 {lang}）"),
            searched,
        ))
    }

    /// 从系统目录加载（`/usr/share/hunspell`），语言取 `LC_MESSAGES` / `LANG`。
    pub fn system() -> Result<Self, SpellUnavailable> {
        Self::from_dir(HUNSPELL_DIR, &system_language())
    }

    /// 词典语言（文件名主干，如 `en_US`）。
    pub fn language(&self) -> &str {
        &self.language
    }

    /// 单个词是否拼写正确。调用方负责分词。
    pub fn check_word(&self, word: &str) -> bool {
        self.dictionary.check(word)
    }

    /// 检查整段文本，返回错词区间（字符下标）。
    ///
    /// 只处理拉丁词；CJK、数字、标点、空白都不是词的一部分，因此中文不会产生误报。
    pub fn issues(&self, text: &str) -> Vec<SpellIssue> {
        latin_words(text)
            .into_iter()
            .filter(|(_, _, word)| !self.dictionary.check(word))
            .map(|(start, end, _)| SpellIssue::new(start, end))
            .collect()
    }
}

/// 拉丁词字符：ASCII 字母 + Latin-1 / Latin Extended-A/B。
///
/// 刻意不把 CJK 算进来 —— 任务书要求中文不误报，而 hunspell 的中文词典在
/// `/usr/share/hunspell` 里基本不存在；把中文切给英文词典只会制造满屏红线。
fn is_latin_word_char(c: char) -> bool {
    c.is_ascii_alphabetic() || ('\u{00C0}'..='\u{024F}').contains(&c)
}

/// 由环境变量推导语言名：`LC_MESSAGES` 优先，其次 `LANG`；去掉 `.UTF-8` 与 `@modifier`。
pub fn system_language() -> String {
    for key in ["LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(key) {
            let value = value.trim();
            if !value.is_empty() && value != "C" && value != "POSIX" {
                return value
                    .split('.')
                    .next()
                    .unwrap_or(value)
                    .split('@')
                    .next()
                    .unwrap_or(value)
                    .replace('-', "_");
            }
        }
    }
    "en_US".to_string()
}

/// 语言候选顺序：精确 → 基础语言 → `en_US`。去重，避免 `en_US` 重复查两次。
fn locale_candidates(lang: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut push = |value: &str| {
        if !value.is_empty() && !out.iter().any(|v: &String| v == value) {
            out.push(value.to_string());
        }
    };
    push(lang);
    if let Some(base) = lang.split(['_', '-']).next() {
        push(base);
    }
    push("en_US");
    out
}

/// 检查会话：去抖 + 按词缓存 + 不可用状态。
///
/// 词典加载失败后不再每帧重试 —— 一次失败即固定为 `Unavailable`，直到调用方换 checker。
#[derive(Clone)]
pub struct SpellSession {
    checker: Option<Arc<SpellChecker>>,
    unavailable: Option<SpellUnavailable>,
    load_attempted: bool,
    cache: HashMap<String, bool>,
    issues: Vec<SpellIssue>,
    pending: String,
    checked: String,
    elapsed: f64,
}

impl fmt::Debug for SpellSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpellSession")
            .field("language", &self.checker.as_ref().map(|c| c.language()))
            .field("unavailable", &self.unavailable)
            .field("issues", &self.issues)
            .field("pending", &self.pending)
            .field("checked", &self.checked)
            .field("elapsed", &self.elapsed)
            .finish_non_exhaustive()
    }
}

impl Default for SpellSession {
    fn default() -> Self {
        Self {
            checker: None,
            unavailable: None,
            load_attempted: false,
            cache: HashMap::new(),
            issues: Vec::new(),
            pending: String::new(),
            checked: String::new(),
            elapsed: SPELLCHECK_DEBOUNCE_SECS,
        }
    }
}

impl SpellSession {
    pub fn new() -> Self {
        Self::default()
    }

    /// 用已加载的词典建会话（应用自带词典 / 测试）。
    pub fn with_checker(checker: SpellChecker) -> Self {
        Self {
            checker: Some(Arc::new(checker)),
            load_attempted: true,
            ..Self::default()
        }
    }

    /// 用一次加载结果建会话：`Err` 固定为不可用，输入不受影响。
    pub fn from_result(result: Result<SpellChecker, SpellUnavailable>) -> Self {
        match result {
            Ok(checker) => Self::with_checker(checker),
            Err(err) => Self {
                unavailable: Some(err),
                load_attempted: true,
                ..Self::default()
            },
        }
    }

    pub fn checker(&self) -> Option<&SpellChecker> {
        self.checker.as_deref()
    }

    /// 不可用原因；词典正常时为 `None`。
    pub fn unavailable(&self) -> Option<&SpellUnavailable> {
        self.unavailable.as_ref()
    }

    pub fn issues(&self) -> &[SpellIssue] {
        &self.issues
    }

    /// 还有多少秒到下一次检查；没有待检查文本时 `None`。
    pub fn remaining_secs(&self) -> Option<f64> {
        if self.pending == self.checked {
            return None;
        }
        Some((SPELLCHECK_DEBOUNCE_SECS - self.elapsed).max(0.0))
    }

    /// 推进去抖计时。返回 true 表示错词区间变了（宿主应重绘）。
    ///
    /// 文本一变先清旧区间：旧下标套在新文本上会标错位置，比晚 150 ms 出现更糟。
    pub fn tick(&mut self, text: &str, dt: f64) -> bool {
        if text != self.pending {
            let had_issues = !self.issues.is_empty();
            self.pending = text.to_string();
            self.issues.clear();
            self.elapsed = 0.0;
            if text.is_empty() {
                self.checked.clear();
                return had_issues;
            }
            return had_issues;
        }
        if self.pending == self.checked || self.pending.is_empty() {
            return false;
        }
        self.elapsed += dt.max(0.0);
        if self.elapsed + f64::EPSILON < SPELLCHECK_DEBOUNCE_SECS {
            return false;
        }
        self.run_now()
    }

    /// 立即检查当前待处理文本（测试 / 程序化设值后刷新）。返回区间是否变化。
    pub fn force(&mut self, text: &str) -> bool {
        if text != self.pending {
            self.pending = text.to_string();
        }
        self.elapsed = SPELLCHECK_DEBOUNCE_SECS;
        if text.is_empty() {
            let changed = !self.issues.is_empty();
            self.issues.clear();
            self.checked.clear();
            return changed;
        }
        self.run_now()
    }

    fn run_now(&mut self) -> bool {
        let before = std::mem::take(&mut self.issues);
        self.checked = self.pending.clone();
        self.elapsed = SPELLCHECK_DEBOUNCE_SECS;
        if !self.load_attempted {
            self.load_attempted = true;
            match SpellChecker::system() {
                Ok(checker) => self.checker = Some(Arc::new(checker)),
                Err(err) => self.unavailable = Some(err),
            }
        }
        let Some(checker) = self.checker.as_deref() else {
            return !before.is_empty();
        };
        if self.cache.len() > 8192 {
            self.cache.clear();
        }
        for (start, end, word) in latin_words(&self.checked) {
            let ok = *self
                .cache
                .entry(word.to_string())
                .or_insert_with(|| checker.check_word(word));
            if !ok {
                self.issues.push(SpellIssue::new(start, end));
            }
        }
        self.issues != before
    }
}

/// 分词：返回 `(起始字符下标, 结束字符下标, 词)`，与 [`SpellChecker::issues`] 同口径。
fn latin_words(text: &str) -> Vec<(usize, usize, &str)> {
    // (字符下标, 字节下标, 字符) —— 字符下标用于 `SpellIssue` / 排版，字节下标只用于切片。
    let chars: Vec<(usize, usize, char)> = text
        .char_indices()
        .enumerate()
        .map(|(index, (byte, ch))| (index, byte, ch))
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !is_latin_word_char(chars[i].2) {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        while i < chars.len() {
            let c = chars[i].2;
            if is_latin_word_char(c) {
                i += 1;
                continue;
            }
            if matches!(c, '\'' | '’' | '-')
                && i + 1 < chars.len()
                && is_latin_word_char(chars[i + 1].2)
            {
                i += 1;
                continue;
            }
            break;
        }
        let byte_start = chars[start].1;
        let byte_end = if i < chars.len() {
            chars[i].1
        } else {
            text.len()
        };
        out.push((start, i, &text[byte_start..byte_end]));
    }
    out
}

/// 控件侧的开关 + 会话。默认关；关时 `tick` 立即返回，不建会话、不碰文件系统。
#[derive(Debug, Clone, Default)]
pub struct SpellCheck {
    enabled: bool,
    session: Option<SpellSession>,
}

impl PartialEq for SpellCheck {
    /// 控件 `PartialEq` 只关心「开关 + 当前错词区间」这两项可观察状态；
    /// 词典本体与缓存不参与比较（它们不改变同一文本下的绘制结果）。
    fn eq(&self, other: &Self) -> bool {
        self.enabled == other.enabled && self.issues() == other.issues()
    }
}

impl SpellCheck {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_enabled(enabled: bool) -> Self {
        let mut this = Self::new();
        this.set_enabled(enabled);
        this
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.session = None;
        }
    }

    /// 注入自带词典（同时启用检查）。
    pub fn set_checker(&mut self, checker: SpellChecker) {
        self.enabled = true;
        self.session = Some(SpellSession::with_checker(checker));
    }

    pub fn set_session(&mut self, session: SpellSession) {
        self.enabled = true;
        self.session = Some(session);
    }

    pub fn session(&self) -> Option<&SpellSession> {
        self.session.as_ref()
    }

    pub fn issues(&self) -> &[SpellIssue] {
        self.session
            .as_ref()
            .map(SpellSession::issues)
            .unwrap_or(&[])
    }

    pub fn unavailable(&self) -> Option<&SpellUnavailable> {
        self.session.as_ref().and_then(SpellSession::unavailable)
    }

    /// 推进检查。禁用时零开销；首次启用会懒建会话。
    pub fn tick(&mut self, text: &str, dt: f64) -> bool {
        if !self.enabled {
            return false;
        }
        self.session
            .get_or_insert_with(SpellSession::new)
            .tick(text, dt)
    }

    /// 立即检查（程序化设值 / 截图 / 测试）。
    pub fn force(&mut self, text: &str) -> bool {
        if !self.enabled {
            return false;
        }
        self.session
            .get_or_insert_with(SpellSession::new)
            .force(text)
    }

    /// 到下一次检查的秒数；禁用或没有待检查文本时为 `None`。
    pub fn remaining_secs(&self) -> Option<f64> {
        if !self.enabled {
            return None;
        }
        self.session.as_ref().and_then(SpellSession::remaining_secs)
    }

    /// 该文本是否还需要一次检查（首次启用 / 文本变过 / 去抖未到期）。
    ///
    /// 绘制期据此登记定时器：非聚焦、没有动画的输入框也要能把拼写检查跑完。
    pub fn needs_check(&self, text: &str) -> bool {
        if !self.enabled || text.is_empty() {
            return false;
        }
        match &self.session {
            None => true,
            Some(session) => session.pending != text || session.pending != session.checked,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hunspell")
    }

    fn fixture() -> SpellChecker {
        SpellChecker::from_files(
            fixture_dir().join("kanesumi_test.aff"),
            fixture_dir().join("kanesumi_test.dic"),
        )
        .expect("测试词典应能加载")
    }

    #[test]
    fn missing_dictionary_returns_unavailable() {
        let err = SpellChecker::from_dir(fixture_dir(), "zz_ZZ").expect_err("不应找到词典");
        assert!(err.reason.contains("没有可用的 hunspell 词典"));
        assert!(err.searched.iter().any(|p| p.ends_with("zz_ZZ.dic")));
        assert!(err.searched.iter().any(|p| p.ends_with("en_US.dic")));
        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn flags_misspelled_word() {
        assert_eq!(fixture().issues("teh"), vec![SpellIssue::new(0, 3)]);
        assert_eq!(
            fixture().issues("this is a teh test"),
            vec![SpellIssue::new(10, 13)]
        );
    }

    #[test]
    fn accepts_correct_words() {
        assert!(
            fixture()
                .issues("this is a correct test sentence")
                .is_empty()
        );
    }

    #[test]
    fn chinese_text_has_no_issues() {
        let checker = fixture();
        assert!(checker.issues("中文测试，这是错词吗").is_empty());
        assert!(checker.issues("中文 hello 中文").is_empty());
    }

    #[test]
    fn debounce_waits_150ms() {
        let mut session = SpellSession::with_checker(fixture());
        // 第一帧只登记文本变更（变更时刻没有更精确的时间戳），此后按 dt 累计。
        assert!(!session.tick("teh", 0.100));
        assert!(session.issues().is_empty(), "去抖期内不应提前出结果");
        assert!(!session.tick("teh", 0.100));
        assert!(!session.tick("teh", 0.040));
        assert!(session.tick("teh", 0.020));
        assert_eq!(session.issues(), &[SpellIssue::new(0, 3)]);
        assert!(session.remaining_secs().is_none());
    }

    #[test]
    fn cache_does_not_cross_words() {
        let mut session = SpellSession::with_checker(fixture());
        assert!(session.force("teh"));
        assert_eq!(session.issues(), &[SpellIssue::new(0, 3)]);
        assert!(session.force("the"));
        assert!(session.issues().is_empty(), "正确词不能被上一个错词污染");
        assert!(session.force("teh"));
        assert_eq!(session.issues(), &[SpellIssue::new(0, 3)]);
        assert_eq!(session.cache.len(), 2);
    }

    #[test]
    fn disabled_is_zero_cost() {
        let mut check = SpellCheck::default();
        assert!(!check.enabled());
        assert!(!check.tick("teh", 10.0));
        assert!(check.session().is_none(), "禁用时不应建会话");
        assert!(check.issues().is_empty());
        assert!(check.remaining_secs().is_none());
    }

    #[test]
    fn unavailable_session_degrades_without_panic() {
        let err = SpellChecker::from_dir(fixture_dir(), "zz_ZZ").unwrap_err();
        let mut session = SpellSession::from_result(Err(err));
        assert!(!session.force("teh"));
        assert!(session.issues().is_empty());
        assert!(session.unavailable().is_some());
    }

    #[test]
    fn text_box_draws_error_underline_only_when_enabled() {
        use crate::text_box::MetroTextBox;
        use kanesumi_canvas::{Scene, SceneCommand};
        use kanesumi_core::{MetroTheme, Rect};
        use kanesumi_element::testing::test_engine;

        let theme = MetroTheme::ether_dark();
        let engine = test_engine();
        let critical = theme.status.critical;

        let mut on = MetroTextBox::new()
            .with_text("this is a teh test")
            .with_spell_checker(fixture());
        assert!(on.refresh_spellcheck());
        assert_eq!(on.spellcheck_issues(), &[SpellIssue::new(10, 13)]);
        let mut scene = Scene::default();
        on.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 320.0, 32.0),
            &mut scene,
        );
        let underline = |scene: &Scene| {
            scene
                .commands
                .iter()
                .filter(|cmd| {
                    matches!(
                        cmd,
                        SceneCommand::FillRect { color, rect, .. }
                            if *color == critical && (rect.size.height - 1.0).abs() < 1e-4
                    )
                })
                .count()
        };
        assert!(underline(&scene) >= 1, "开启后应画错误色下划线");

        let mut off = MetroTextBox::new().with_text("this is a teh test");
        assert!(!off.refresh_spellcheck());
        let mut scene = Scene::default();
        off.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 320.0, 32.0),
            &mut scene,
        );
        assert_eq!(underline(&scene), 0, "默认关不应画下划线");
    }

    #[test]
    fn text_editor_draws_error_underline_after_debounce() {
        use crate::text_editor::MetroTextEditor;
        use kanesumi_canvas::SceneCommand;
        use kanesumi_core::MetroTheme;
        use kanesumi_element::testing::TestHarness;
        use kanesumi_element::{Align, LayoutProps};

        let critical = MetroTheme::ether_dark().status.critical;
        let mut h = TestHarness::new(520.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroTextEditor::new()
                .with_text("this is a teh test")
                .with_spell_checker(fixture()),
            LayoutProps::default()
                .with_width(Some(420.0))
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        for _ in 0..20 {
            h.frame();
        }
        let issues = h
            .tree
            .edit::<MetroTextEditor, _>(id, |editor, _| editor.spellcheck_issues().to_vec())
            .unwrap_or_default();
        assert_eq!(issues, vec![SpellIssue::new(10, 13)], "去抖后应命中 teh");
        let count = h
            .last
            .scene
            .commands
            .iter()
            .filter(|cmd| {
                matches!(
                    cmd,
                    SceneCommand::FillRect { color, rect, .. }
                        if *color == critical
                            && (rect.size.height - 1.0).abs() < 1e-4
                            && rect.size.width > 1.0
                )
            })
            .count();
        assert!(count >= 1, "多行编辑框去抖后应画错误色下划线");
    }
}
