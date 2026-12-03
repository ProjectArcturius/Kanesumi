// action.rs —— 应用内动作注册表与快捷键（tp-b3）。
//
// 为什么要有这一层：菜单项过去只带一个显示用的 `shortcut: Option<String>`，快捷键由各应用
// 自己解析，Alt 助记符也进不了元素树 —— 同一份「这个命令绑定 Ctrl+S」的真相被抄成三份
// （菜单显示串 / 应用 `on_key` / 无障碍动作），改一处就漂移。这里把动作、显示名、快捷键、
// 助记符收进一张表，菜单只引用 `ActionId`，按键先查表再走原路径。
//
// 键位串语法与 Ether 的 `ether_types::shortcuts` 完全一致（这次不新增语法、不新增依赖）：
// 修饰键 Ctrl / Alt / Shift / Super 前缀 + keysym 名，如 `Ctrl+S`、`Super+Shift+s`、
// `F5`、`Print`。差别只有一处：本仓按逻辑键 `Key` 匹配，而不是合成器的 keysym ——
// 见 [`Keyspec::matches`] 对字母键 Shift 位的说明。
//
// 本模块不做跨进程全局快捷键（那是合成器侧 `shortcuts.toml` 的职责），只做应用内注册表。

use crate::event::{Key, Modifiers};

// ── 键位串 ────────────────────────────────────────────────────────────────

/// 解析后的键位组合：四个修饰键布尔 + 一个键名（规范化后）。
///
/// `key` 保持键名大小写（`S` 与 `s` 在物理键盘上是两个不同按键）；修饰键名大小写不敏感。
/// 单独写一个修饰键名（如 `Super`）视为「该修饰键自身的键」—— 键名映射为 `Super_L`
/// 且对应修饰位同时置位（按下即满足）。元素树路由只认 `Key`，不单独派发修饰键自身。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Keyspec {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub logo: bool,
    pub key: String,
}

/// 键位串解析错误（中文，可直接展示）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyspecError(pub String);

impl std::fmt::Display for KeyspecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for KeyspecError {}

/// 修饰键种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mod {
    Ctrl,
    Alt,
    Shift,
    Logo,
}

/// 修饰键名 → 种类（大小写不敏感）。`super_l` / `meta` / `win` / `logo` 归 Super。
fn modifier(tok: &str) -> Option<Mod> {
    match tok.to_ascii_lowercase().as_str() {
        "ctrl" | "control" => Some(Mod::Ctrl),
        "alt" => Some(Mod::Alt),
        "shift" => Some(Mod::Shift),
        "super" | "super_l" | "meta" | "win" | "logo" | "mod4" => Some(Mod::Logo),
        _ => None,
    }
}

/// 键名别名：单独写一个修饰键名时映射到左侧键名。
fn canonical_key_name(tok: &str) -> &str {
    match tok.to_ascii_lowercase().as_str() {
        "super" | "meta" | "win" | "logo" | "mod4" => "Super_L",
        "super_r" => "Super_R",
        "ctrl" | "control" => "Control_L",
        "alt" => "Alt_L",
        "shift" => "Shift_L",
        _ => tok,
    }
}

/// 键名的词法检查：ASCII 字母开头，后接字母 / 数字 / 下划线，长度 ≤ 48。
fn valid_key_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() => {}
        _ => return false,
    }
    name.len() <= 48 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// 解析键位串（`Ctrl+S` / `XF86AudioMicMute` / `Super`）。`+` 分段：
/// 除最后一段外必须都是修饰键名；最后一段是键名。返回 `Err` 时文案可直接展示。
pub fn parse_keyspec(raw: &str) -> Result<Keyspec, KeyspecError> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(KeyspecError("键位串不能为空".into()));
    }
    let parts: Vec<&str> = raw.split('+').map(str::trim).collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err(KeyspecError(format!("`{raw}`：`+` 两侧不能为空")));
    }
    let (key_tok, mod_toks) = parts.split_last().expect("非空已判");
    if !valid_key_name(key_tok) {
        return Err(KeyspecError(format!("`{key_tok}` 不是合法的键名")));
    }
    let mut spec = Keyspec {
        key: canonical_key_name(key_tok).to_string(),
        ..Keyspec::default()
    };
    let mut seen: Vec<Mod> = Vec::new();
    for tok in mod_toks {
        let Some(m) = modifier(tok) else {
            // 前置段必须是修饰键；把裸键名放在前面是用法错误（`S+Super`）。
            return Err(KeyspecError(format!("`{tok}` 不是修饰键，修饰键名必须在前")));
        };
        if seen.contains(&m) {
            return Err(KeyspecError(format!("修饰键 `{tok}` 重复")));
        }
        seen.push(m);
        match m {
            Mod::Ctrl => spec.ctrl = true,
            Mod::Alt => spec.alt = true,
            Mod::Shift => spec.shift = true,
            Mod::Logo => spec.logo = true,
        }
    }
    // 单独写一个修饰键名：同时置位该修饰位（按下它自身即可满足）。
    if mod_toks.is_empty()
        && let Some(m) = modifier(key_tok)
    {
        match m {
            Mod::Ctrl => spec.ctrl = true,
            Mod::Alt => spec.alt = true,
            Mod::Shift => spec.shift = true,
            Mod::Logo => spec.logo = true,
        }
    }
    Ok(spec)
}

/// 规范化渲染键位串（修饰键固定顺序 Ctrl+Alt+Shift+Super，再接键名）。
pub fn render_keyspec(spec: &Keyspec) -> String {
    let mut out = String::new();
    if spec.ctrl {
        out.push_str("Ctrl+");
    }
    if spec.alt {
        out.push_str("Alt+");
    }
    if spec.shift {
        out.push_str("Shift+");
    }
    if spec.logo {
        out.push_str("Super+");
    }
    out.push_str(&spec.key);
    out
}

/// 逻辑键 → 键名（与 `ether_types::shortcuts` 的 keysym 名同拼写）。
/// 返回 `None` 表示本层无法表达（`Unknown` 原始 keysym、修饰键自身），不参与应用内匹配。
fn key_token(key: Key) -> Option<String> {
    let named = match key {
        Key::Char(' ') => "space",
        Key::Char(c) => return Some(c.to_string()),
        Key::Enter => "Return",
        Key::Backspace => "BackSpace",
        Key::Escape => "Escape",
        Key::Tab => "Tab",
        Key::Space => "space",
        Key::Insert => "Insert",
        Key::Delete => "Delete",
        Key::Home => "Home",
        Key::End => "End",
        Key::PageUp => "Page_Up",
        Key::PageDown => "Page_Down",
        Key::Left => "Left",
        Key::Right => "Right",
        Key::Up => "Up",
        Key::Down => "Down",
        Key::F(n) => return Some(format!("F{n}")),
        Key::Unknown(_) => return None,
    };
    Some(named.to_string())
}

/// 键名是否单个 ASCII 字母。
///
/// 字母键的 Shift 位不参与比较：`Key::Char('S')` 本身就是「Shift+s 的产物」，
/// 若再要求绑定里写 `Shift+`，`Ctrl+S` 会被逼着按 Ctrl+Shift+S 才能触发。
/// 大写 / 小写的区分仍由字符本身承担（`Ctrl+S` 与 `Ctrl+s` 是两个不同按键）。
fn is_letter(token: &str) -> bool {
    token.len() == 1 && token.as_bytes()[0].is_ascii_alphabetic()
}

impl Keyspec {
    /// 解析键位串（[`parse_keyspec`] 的方法形态）。
    pub fn parse(raw: &str) -> Result<Self, KeyspecError> {
        parse_keyspec(raw)
    }

    /// 规范化渲染（[`render_keyspec`] 的方法形态）。
    pub fn render(&self) -> String {
        render_keyspec(self)
    }

    /// 逻辑按键是否命中本键位串。
    ///
    /// 修饰位比较是精确的（与合成器快捷键一致：多按一个修饰键不算命中），**字母键的
    /// Shift 位例外** —— 见 [`is_letter`]。`Key::Unknown`（XF86 / 修饰键自身）不匹配：
    /// 那类键归合成器与系统，应用内注册表不接管。
    pub fn matches(&self, key: Key, modifiers: Modifiers) -> bool {
        if self.ctrl != modifiers.ctrl
            || self.alt != modifiers.alt
            || self.logo != modifiers.super_key
        {
            return false;
        }
        let Some(token) = key_token(key) else {
            return false;
        };
        if is_letter(&token) {
            self.key == token
        } else {
            self.shift == modifiers.shift && self.key == token
        }
    }

    /// 冲突判定用的归一化键位：字母键不带 Shift（与 [`matches`](Self::matches) 同口径），
    /// 其余键保留 Shift。两个归一化结果相同的绑定必然命中同一次按键 —— 注册时按它判冲突。
    pub fn conflict_key(&self) -> String {
        let mut spec = self.clone();
        if is_letter(&spec.key) {
            spec.shift = false;
        }
        spec.render()
    }

    /// 是否「只有修饰键」的绑定（如 `Super`）。应用内路由不派发这类绑定，
    /// 保留本判定是为了与 `ether_types::shortcuts` 的语法语义对齐。
    pub fn is_modifier_only(&self) -> bool {
        let (key_is, bit) = match self.key.as_str() {
            "Super_L" | "Super_R" => (true, self.logo),
            "Control_L" | "Control_R" => (true, self.ctrl),
            "Alt_L" | "Alt_R" => (true, self.alt),
            "Shift_L" | "Shift_R" => (true, self.shift),
            _ => (false, false),
        };
        let count = [self.ctrl, self.alt, self.shift, self.logo]
            .iter()
            .filter(|b| **b)
            .count();
        key_is && bit && count == 1
    }
}

impl std::fmt::Display for Keyspec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.render())
    }
}

// ── 动作 ──────────────────────────────────────────────────────────────────

/// 动作标识（稳定字符串）：菜单项、快捷键、无障碍动作共用同一个身份。
///
/// 用 `String` 而不是入库枚举：第三方应用的动作集合由应用决定，框架不该替它编号；
/// 字符串同时也是日志 / 设置文件里的键，跨版本稳定。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActionId(String);

impl ActionId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ActionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for ActionId {
    fn from(v: &str) -> Self {
        Self::new(v)
    }
}

impl From<String> for ActionId {
    fn from(v: String) -> Self {
        Self::new(v)
    }
}

impl AsRef<str> for ActionId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// 一条动作的静态信息：命令身份 + 显示名 + 快捷键 + Alt 助记符。
///
/// 「命令」本身不在表里存闭包：元素树是保留树，回调由应用在
/// `TreeApp::on_command(id)` 里按 id 分派；这样注册表可以 `Clone` / `Debug`，
/// 也不会在表里藏住应用的借用。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ActionEntry {
    /// 动作标识（菜单 / 快捷键 / 无障碍共用）。
    pub id: ActionId,
    /// 显示名（菜单标签、无障碍名字）。
    pub name: String,
    /// 快捷键（已解析）；`None` = 不绑定。
    pub shortcut: Option<Keyspec>,
    /// Alt 助记符（单字符；匹配时大小写不敏感）。
    pub mnemonic: Option<char>,
    /// 可用。禁用动作仍占用快捷键（供重新启用），但不会被派发。
    pub enabled: bool,
}

impl ActionEntry {
    /// 新建一条动作（无快捷键、无助记符、可用）。
    pub fn new(id: impl Into<ActionId>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            shortcut: None,
            mnemonic: None,
            enabled: true,
        }
    }

    /// 绑定快捷键（键位串语法见 [`parse_keyspec`]）；非法串当场返回可展示的错误。
    pub fn with_shortcut(mut self, raw: &str) -> Result<Self, KeyspecError> {
        self.shortcut = Some(parse_keyspec(raw)?);
        Ok(self)
    }

    /// 绑定已解析的键位。
    pub fn with_keyspec(mut self, spec: Keyspec) -> Self {
        self.shortcut = Some(spec);
        self
    }

    /// 设置 Alt 助记符。
    pub fn with_mnemonic(mut self, mnemonic: char) -> Self {
        self.mnemonic = Some(mnemonic);
        self
    }

    /// 标记为禁用（仍占用快捷键）。
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    /// 快捷键显示文本（菜单 / 无障碍 AcceleratorKey 用）。
    pub fn shortcut_text(&self) -> Option<String> {
        self.shortcut.as_ref().map(Keyspec::render)
    }
}

/// 一个快捷键冲突：`keys` 已被 `existing` 占用，`incoming` 又想注册。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ActionConflict {
    /// 归一化后的键位串（可直接展示，如 `Ctrl+S`）。
    pub keys: String,
    /// 先注册、已占用该键位的动作。
    pub existing: ActionId,
    /// 本次注册的动作。
    pub incoming: ActionId,
}

impl std::fmt::Display for ActionConflict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "快捷键 {} 已被动作「{}」占用，不能再注册给「{}」",
            self.keys, self.existing, self.incoming
        )
    }
}

/// 注册 / 改绑失败的原因（文案可直接展示）。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ActionError {
    /// 同 id 已注册（先注销再改）。
    DuplicateId { id: ActionId },
    /// 快捷键已被其它动作占用。
    ShortcutConflict { conflict: ActionConflict },
    /// 改绑的动作不存在。
    UnknownId { id: ActionId },
}

impl std::fmt::Display for ActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActionError::DuplicateId { id } => write!(f, "动作「{id}」已注册"),
            ActionError::ShortcutConflict { conflict } => write!(f, "{conflict}"),
            ActionError::UnknownId { id } => write!(f, "动作「{id}」未注册"),
        }
    }
}

impl std::error::Error for ActionError {}

// ── 注册表 ────────────────────────────────────────────────────────────────

/// 应用内动作注册表。
///
/// 不变量：同一 `ActionId` 只出现一次；同一归一化键位（[`Keyspec::conflict_key`]）只绑给
/// 一个动作。两个不变量都在 [`register`](Self::register) / [`set_shortcut`](Self::set_shortcut)
/// 里当场检查并返回 [`ActionError`]，菜单与快捷键因此永远引用同一份真相。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ActionRegistry {
    entries: Vec<ActionEntry>,
}

impl ActionRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册一条动作。违规时返回明确错误且不改表。
    pub fn register(&mut self, entry: ActionEntry) -> Result<(), ActionError> {
        if self.entries.iter().any(|e| e.id == entry.id) {
            return Err(ActionError::DuplicateId { id: entry.id });
        }
        if let Some(spec) = entry.shortcut.as_ref() {
            let keys = spec.conflict_key();
            if let Some(existing) = self
                .entries
                .iter()
                .find(|e| {
                    e.shortcut
                        .as_ref()
                        .is_some_and(|s| s.conflict_key() == keys)
                })
                .map(|e| e.id.clone())
            {
                return Err(ActionError::ShortcutConflict {
                    conflict: ActionConflict {
                        keys,
                        existing,
                        incoming: entry.id,
                    },
                });
            }
        }
        self.entries.push(entry);
        Ok(())
    }

    /// 注销；返回是否真的删掉了。
    pub fn unregister(&mut self, id: &ActionId) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| &e.id != id);
        self.entries.len() != before
    }

    pub fn get(&self, id: &ActionId) -> Option<&ActionEntry> {
        self.entries.iter().find(|e| &e.id == id)
    }

    pub fn get_mut(&mut self, id: &ActionId) -> Option<&mut ActionEntry> {
        self.entries.iter_mut().find(|e| &e.id == id)
    }

    /// 按注册顺序迭代。
    pub fn iter(&self) -> impl Iterator<Item = &ActionEntry> {
        self.entries.iter()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 快捷键显示文本（菜单 / 无障碍 AcceleratorKey 用）。
    pub fn shortcut_text(&self, id: &ActionId) -> Option<String> {
        self.get(id).and_then(ActionEntry::shortcut_text)
    }

    /// 改绑快捷键。`None` = 取消绑定；冲突 / 未知 id 返回错误且不改表。
    pub fn set_shortcut(
        &mut self,
        id: &ActionId,
        shortcut: Option<Keyspec>,
    ) -> Result<(), ActionError> {
        if let Some(spec) = shortcut.as_ref() {
            let keys = spec.conflict_key();
            if let Some(existing) = self
                .entries
                .iter()
                .filter(|e| &e.id != id)
                .find(|e| {
                    e.shortcut
                        .as_ref()
                        .is_some_and(|s| s.conflict_key() == keys)
                })
                .map(|e| e.id.clone())
            {
                return Err(ActionError::ShortcutConflict {
                    conflict: ActionConflict {
                        keys,
                        existing,
                        incoming: id.clone(),
                    },
                });
            }
        }
        let entry = self
            .get_mut(id)
            .ok_or_else(|| ActionError::UnknownId { id: id.clone() })?;
        entry.shortcut = shortcut;
        Ok(())
    }

    /// 启用 / 禁用动作；返回动作是否存在。
    pub fn set_enabled(&mut self, id: &ActionId, enabled: bool) -> bool {
        match self.get_mut(id) {
            Some(entry) => {
                entry.enabled = enabled;
                true
            }
            None => false,
        }
    }

    /// 按键命中的动作（注册顺序取首个；禁用动作不参与派发）。
    pub fn lookup_shortcut(&self, key: Key, modifiers: Modifiers) -> Option<&ActionEntry> {
        self.entries.iter().find(|e| {
            e.enabled
                && e.shortcut
                    .as_ref()
                    .is_some_and(|spec| spec.matches(key, modifiers))
        })
    }

    /// Alt 助记符命中的动作（大小写不敏感；禁用动作不参与派发）。
    pub fn lookup_mnemonic(&self, mnemonic: char) -> Option<&ActionEntry> {
        let needle = mnemonic.to_ascii_lowercase();
        self.entries.iter().find(|e| {
            e.enabled
                && e.mnemonic
                    .is_some_and(|m| m.to_ascii_lowercase() == needle)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ActionId, Tree};
    use kanesumi_core::MetroTheme;

    fn spec(raw: &str) -> Keyspec {
        parse_keyspec(raw).unwrap_or_else(|e| panic!("`{raw}` 应合法：{e}"))
    }

    fn ctrl() -> Modifiers {
        Modifiers { ctrl: true, ..Modifiers::NONE }
    }

    fn alt() -> Modifiers {
        Modifiers { alt: true, ..Modifiers::NONE }
    }

    /// 语法与 Ether `ether_types::shortcuts` 同源：大小写、修饰顺序、单独修饰键。
    #[test]
    fn keyspec_parse_and_render_match_ether_syntax() {
        let s = spec("shift + super + s");
        assert!(s.shift && s.logo && !s.ctrl && !s.alt);
        assert_eq!(s.key, "s");
        assert_eq!(render_keyspec(&s), "Shift+Super+s");

        // 大小写是不同键。
        assert_ne!(spec("Ctrl+S").key, spec("Ctrl+s").key);
        assert_eq!(spec("Ctrl+S").key, "S");
        assert_eq!(spec("Ctrl+s").key, "s");

        // 单独修饰键名 → 左键 + 修饰位置位。
        let alone = spec("Super");
        assert!(alone.logo && alone.key == "Super_L");
        assert!(alone.is_modifier_only());

        for bad in ["", "  ", "Ctrl+", "+S", "Ctrl+Ctrl+S", "S+Super", "Ctrl+Shift+@", "1Key"] {
            assert!(parse_keyspec(bad).is_err(), "`{bad}` 应判非法");
        }
    }

    /// 冲突归一化：字母键忽略 Shift，具名键保留 Shift。
    #[test]
    fn conflict_key_treats_letter_shift_as_implied() {
        assert_eq!(spec("Ctrl+S").conflict_key(), spec("Ctrl+Shift+S").conflict_key());
        assert_ne!(spec("Ctrl+S").conflict_key(), spec("Ctrl+s").conflict_key());
        assert_ne!(spec("Ctrl+Tab").conflict_key(), spec("Ctrl+Shift+Tab").conflict_key());
    }

    /// 匹配：字母键的 Shift 由字符大小写承担；具名键 Shift 精确比较。
    #[test]
    fn keyspec_matches_logical_keys() {
        let save = spec("Ctrl+S");
        assert!(save.matches(Key::Char('S'), Modifiers { ctrl: true, shift: true, ..Modifiers::NONE }));
        assert!(save.matches(Key::Char('S'), ctrl()));
        assert!(!save.matches(Key::Char('s'), ctrl()), "小写 s 不是同一个键");
        assert!(!save.matches(Key::Char('S'), Modifiers::NONE));
        assert!(!save.matches(Key::Char('S'), Modifiers { ctrl: true, alt: true, ..Modifiers::NONE }));

        let prev = spec("Ctrl+Shift+Tab");
        assert!(prev.matches(Key::Tab, Modifiers { ctrl: true, shift: true, ..Modifiers::NONE }));
        assert!(!prev.matches(Key::Tab, ctrl()));

        assert!(spec("F5").matches(Key::F(5), Modifiers::NONE));
        assert!(spec("space").matches(Key::Char(' '), Modifiers::NONE));
        assert!(spec("Return").matches(Key::Enter, Modifiers::NONE));
        // 原始 keysym（XF86 / 修饰键自身）不经应用内注册表。
        assert!(!spec("XF86AudioMute").matches(Key::Unknown(0x1008_ff13), Modifiers::NONE));
    }

    /// 注册 / 注销 / 重复 id / 快捷键冲突（给出冲突双方与键位）。
    #[test]
    fn register_unregister_and_conflicts() {
        let mut reg = ActionRegistry::new();
        reg.register(ActionEntry::new("save", "保存").with_shortcut("Ctrl+S").unwrap())
            .unwrap();
        reg.register(ActionEntry::new("quote", "引用").with_mnemonic('q'))
            .unwrap();
        assert_eq!(reg.len(), 2);
        assert_eq!(reg.shortcut_text(&ActionId::new("save")), Some("Ctrl+S".into()));

        assert_eq!(
            reg.register(ActionEntry::new("save", "再来一次")),
            Err(ActionError::DuplicateId { id: ActionId::new("save") })
        );

        let err = reg
            .register(
                ActionEntry::new("save-as", "另存为")
                    .with_shortcut("Ctrl+Shift+S")
                    .unwrap(),
            )
            .unwrap_err();
        match err {
            ActionError::ShortcutConflict { conflict } => {
                assert_eq!(conflict.keys, "Ctrl+S");
                assert_eq!(conflict.existing, ActionId::new("save"));
                assert_eq!(conflict.incoming, ActionId::new("save-as"));
                assert!(conflict.to_string().contains("Ctrl+S"));
            }
            other => panic!("应为快捷键冲突，实际 {other:?}"),
        }
        assert_eq!(reg.len(), 2, "冲突不得改表");

        // 注销后键位释放。
        assert!(reg.unregister(&ActionId::new("save")));
        assert!(!reg.unregister(&ActionId::new("save")));
        reg.register(
            ActionEntry::new("save-as", "另存为")
                .with_shortcut("Ctrl+Shift+S")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(reg.len(), 2);
    }

    /// 改绑同样冲突检查；禁用动作占位但不派发。
    #[test]
    fn set_shortcut_conflicts_and_disabled_actions_are_not_dispatched() {
        let mut reg = ActionRegistry::new();
        reg.register(ActionEntry::new("open", "打开").with_shortcut("Ctrl+O").unwrap())
            .unwrap();
        reg.register(ActionEntry::new("save", "保存").with_shortcut("Ctrl+S").unwrap())
            .unwrap();
        assert!(matches!(
            reg.set_shortcut(&ActionId::new("save"), Some(spec("Ctrl+O"))),
            Err(ActionError::ShortcutConflict { .. })
        ));
        assert_eq!(reg.shortcut_text(&ActionId::new("save")), Some("Ctrl+S".into()));

        let key = Key::Char('O');
        assert!(reg.lookup_shortcut(key, ctrl()).is_some());
        assert!(reg.set_enabled(&ActionId::new("open"), false));
        assert!(reg.lookup_shortcut(key, ctrl()).is_none());
        assert!(reg.lookup_shortcut(Key::Char('o'), ctrl()).is_none());
        // 仍有第一条占位记录：别的动作不能抢。
        assert!(matches!(
            reg.register(ActionEntry::new("recent", "最近").with_shortcut("Ctrl+O").unwrap()),
            Err(ActionError::ShortcutConflict { .. })
        ));
    }

    /// 树路由：快捷键先于焦点控件；命中后进命令队列，未命中走原路径。
    #[test]
    fn tree_shortcut_preempts_focus_and_queues_command() {
        let mut tree = Tree::new(MetroTheme::ether_dark());
        tree.actions_mut()
            .register(ActionEntry::new("save", "保存").with_shortcut("Ctrl+S").unwrap())
            .unwrap();

        assert!(tree.key_down(Key::Char('S'), Modifiers { ctrl: true, shift: true, ..Modifiers::NONE }));
        assert_eq!(tree.take_commands(), vec![ActionId::new("save")]);

        // 未命中：不进队列，返回 false（原路径继续交给 App）。
        assert!(!tree.key_down(Key::Char('x'), ctrl()));
        assert!(!tree.key_down(Key::Char('s'), Modifiers::NONE));
        assert!(tree.take_commands().is_empty());

        // 按住连发只派发一次，重复按下被吞掉而不是漏给焦点控件。
        let with_shift = Modifiers { ctrl: true, shift: true, ..Modifiers::NONE };
        assert!(tree.key_down_ex(Key::Char('S'), with_shift, true));
        assert!(tree.take_commands().is_empty(), "重复不下发");
    }

    /// Alt 助记符：Alt 按下发布下划线状态；Alt+助记符派发；非 Alt 输入收起状态。
    #[test]
    fn tree_mnemonic_requires_alt_and_tracks_underline_state() {
        let mut tree = Tree::new(MetroTheme::ether_dark());
        tree.actions_mut()
            .register(
                ActionEntry::new("save", "保存")
                    .with_shortcut("Ctrl+S")
                    .unwrap()
                    .with_mnemonic('s'),
            )
            .unwrap();

        assert!(!tree.mnemonics_visible());
        // 修饰状态晚一拍也不能漏掉 Alt 按下（只发布状态）。
        assert!(!tree.key_down(Key::Unknown(0xffe9), Modifiers::NONE));
        assert!(tree.mnemonics_visible());
        assert!(tree.take_commands().is_empty());
        // 普通键收起后再以带修饰的 Alt 按下重放一次。
        assert!(!tree.key_down(Key::Char('z'), Modifiers::NONE));
        assert!(!tree.mnemonics_visible());
        // Alt 自身的按下（原始 keysym 不参与匹配）只发布状态。
        assert!(!tree.key_down(Key::Unknown(0xffe9), alt()));
        assert!(tree.mnemonics_visible(), "Alt 按下应发布助记符下划线状态");
        assert!(tree.take_commands().is_empty());

        // Alt+s 命中助记符。
        assert!(tree.key_down(Key::Char('s'), alt()));
        assert_eq!(tree.take_commands(), vec![ActionId::new("save")]);

        // 非 Alt 输入收起下划线；不带 Alt 的 s 不派发。
        assert!(!tree.key_down(Key::Char('s'), Modifiers::NONE));
        assert!(!tree.mnemonics_visible());
        assert!(tree.take_commands().is_empty());
    }

    /// 未注册助记符 / 禁用动作：Alt+字母不派发，原路径不受影响。
    #[test]
    fn tree_alt_without_mnemonic_does_not_dispatch() {
        let mut tree = Tree::new(MetroTheme::ether_dark());
        tree.actions_mut()
            .register(ActionEntry::new("save", "保存").with_mnemonic('s').disabled())
            .unwrap();
        assert!(!tree.mnemonics_visible());
        tree.key_down(Key::Unknown(0xffe9), alt());
        assert!(!tree.key_down(Key::Char('s'), alt()));
        assert!(!tree.key_down(Key::Char('z'), alt()));
        assert!(tree.take_commands().is_empty());
    }
}
