"""由 hc.json 生成 Kanesumi 控件 → HighContrast 笔刷映射表（Markdown）。
用法: python -I hc_table.py <hc.json> <out.md>
"""
import json, re, sys

SHORT = {
    'SystemColorWindowTextColor': 'WindowText', 'SystemColorWindowColor': 'Window',
    'SystemColorHotlightColor': 'Hotlight', 'SystemColorGrayTextColor': 'GrayText',
    'SystemColorHighlightColor': 'Highlight', 'SystemColorHighlightTextColor': 'HighlightText',
    'SystemColorButtonTextColor': 'ButtonText', 'SystemColorButtonFaceColor': 'ButtonFace',
}
STATES = ['CheckedPointerOver', 'CheckedPressed', 'CheckedDisabled', 'UncheckedPointerOver',
          'UncheckedPressed', 'UncheckedDisabled', 'IndeterminatePointerOver', 'IndeterminatePressed',
          'IndeterminateDisabled', 'SelectedPointerOver', 'SelectedPressed', 'SelectedDisabled',
          'SelectedUnfocused', 'UnselectedPointerOver', 'UnselectedPressed', 'SubMenuOpened', 'PointerOver', 'Pressed', 'Disabled', 'Checked', 'Unchecked',
          'Indeterminate', 'Unselected', 'Selected', 'Focused', 'Unfocused', 'Hover']

# Kanesumi 控件 → [(字典, 键前缀正则)]；A = OS 字典，其余为 WinUI 2.8.7 文件名
MAP = [
    ('MetroButton §1', [('A', r'^Button(Background|Foreground|BorderBrush)')]),
    ('MetroIconButton §2', [('A', r'^AppBarButton(Background|Foreground|BorderBrush)')]),
    ('MetroSwitch §3', [('A', r'^ToggleSwitch')]),
    ('MetroProgressBar §4', [('A', r'^ProgressBar(?!.*ThemeBrush)'), ('ProgressBar_themeresources.xaml', r'')]),
    ('MetroProgressRing §5', [('A', r'^ProgressRing(?!.*ThemeBrush)'), ('ProgressRing_themeresources.xaml', r'')]),
    ('MetroTabRow §6（Pivot）', [('A', r'^PivotHeader')]),
    ('MetroList §7（ListViewItem）', [('A', r'^ListViewItem(?!.*ThemeBrush)')]),
    ('MetroSelectorFlyout §8（ComboBox）', [('A', r'^ComboBox(?!.*ThemeBrush)')]),
    ('MetroDropdownMenu / MetroContextMenu §8（MenuFlyout）', [('A', r'^(MenuFlyout|ToggleMenuFlyoutItem)(?!.*ThemeBrush)')]),
    ('MetroDialog §9（ContentDialog）', [('A', r'^ContentDialog(?!.*ThemeBrush)')]),
    ('MetroMenuBar §8.5', [('A', r'^MenuBar'), ('MenuBar_themeresources.xaml', r'')]),
    ('MetroInfoBar §12', [('InfoBar_themeresources.xaml', r'')]),
    ('MetroExpander §13', [('Expander_themeresources.xaml', r'')]),
    ('MetroInfoBadge §14', [('InfoBadge_themeresources.xaml', r'')]),
    ('MetroPipsPager §15', [('PipsPager_themeresources.xaml', r'')]),
    ('MetroPersonPicture §16', [('A', r'^PersonPicture'), ('PersonPicture_themeresources.xaml', r'')]),
    ('MetroDropDownButton §17', [('DropDownButton_themeresources.xaml', r'')]),
    ('MetroBreadcrumbBar §18', [('BreadcrumbBar_themeresources.xaml', r'')]),
    ('MetroSplitButton §19', [('SplitButton_themeresources.xaml', r'')]),
    ('MetroPagerControl §20', [('PagerControl_themeresources.xaml', r'')]),
    ('MetroRadioButtons §21', [('A', r'^RadioButton(?!.*ThemeBrush)'), ('RadioButtons_themeresources.xaml', r'')]),
    ('MetroTitleBar §23', [('TitleBar_themeresources.xaml', r'')]),
    ('MetroRatingControl §24', [('A', r'^RatingControl'), ('RatingControl_themeresources.xaml', r'')]),
    ('MetroTabView §25', [('TabView_themeresources.xaml', r'')]),
    ('MetroTeachingTip §26', [('TeachingTip_rs1_themeresources.xaml', r'')]),
    ('MetroTreeView §27', [('A', r'^TreeView'), ('TreeView_themeresources.xaml', r'')]),
    ('MetroNavigationView §28', [('A', r'^NavigationView'), ('NavigationView_rs1_themeresources.xaml', r'')]),
    ('MetroColorPicker §29', [('A', r'^ColorPicker'), ('ColorPicker_themeresources.xaml', r'')]),
    ('MetroSwipeControl §32', [('A', r'^SwipeItem'), ('SwipeControl_themeresources.xaml', r'')]),
    ('MetroTextBox / TextField §34（TextControl）', [('A', r'^TextControl(?!.*Theme(Brush|Opacity))')]),
    ('MetroPasswordBox §35', [('A', r'^PasswordBox(?!.*ThemeBrush)')]),
    ('MetroCheckBox §36', [('A', r'^CheckBox(?!.*ThemeBrush)')]),
    ('MetroNumberBox §37', [('NumberBox_themeresources.xaml', r'')]),
    ('MetroAutoSuggestBox §38', [('A', r'^AutoSuggestBox(?!.*ThemeBrush)'), ('AutoSuggestBox_themeresources.xaml', r'')]),
    ('MetroDropdownMenu §39（RadioMenuFlyoutItem）', [('RadioMenuFlyoutItem_themeresources.xaml', r'')]),
    ('MetroCommandBarFlyout §40', [('A', r'^CommandBarFlyout'), ('CommandBarFlyout_themeresources.xaml', r'')]),
    ('MetroScrollView §42（ScrollBar）', [('A', r'^ScrollBar(?!.*ThemeBrush)'), ('ScrollView_rs1_themeresources.xaml', r'')]),
    ('MetroSlider §43', [('A', r'^Slider(?!.*ThemeBrush)')]),
    ('MetroSplitView', [('A', r'^SplitView'), ('SplitView_themeresources.xaml', r'')]),
    ('ToolTip（框架提示）', [('A', r'^ToolTip(?!.*ThemeBrush)')]),
    ('焦点框 / 超链接 / 页面（框架级）', [('A', r'^SystemControl(FocusVisual|Hyperlink|PageBackground(AltHigh|AltMedium)Brush|PageText)')]),
]
NO_UWP = ['MetroTwoPaneView §22（纯布局，无笔刷）', 'MetroParallaxView §30（纯位移，无笔刷）',
          'MetroAnimatedIcon §31', 'MetroGrid §33（纯布局）', 'MetroRepeater §41（无模板笔刷）',
          'MetroStatusBar', 'MetroTextEditor', 'MetroSelectableText', 'MetroRichTextBlock']

def state_of(key):
    for s in STATES:
        if s in key:
            return s
    return 'Normal'

def term(v):
    t = v['terminal']
    if t in SHORT:
        return '**' + SHORT[t] + '**'
    if t.startswith('未定义:'):
        return '未解析（' + t[4:] + '，运行时注入）'
    return '`' + t + '`'

def main():
    r = json.load(open(sys.argv[1], encoding='utf-8'))
    out = []
    for name, srcs in MAP:
        rows = []
        for src, pat in srcs:
            d = r['A'] if src == 'A' else r.get('C:' + src, {})
            for k, v in d.items():
                if pat and not re.search(pat, k):
                    continue
                if src == 'A' and ('ThemeBrush' in k or 'Reveal' in k):
                    continue  # Win8 遗留键 / Reveal 样式键，见 README §5
                if not v['chain']:
                    continue
                first = v['chain'][0]
                # 只收颜色/笔刷：终端是 8 色、Transparent、颜色字面量或未解析键
                t = v['terminal']
                if not (t in SHORT or t == 'Transparent' or re.match(r'#[0-9A-Fa-f]{6,8}$', t)
                        or t.startswith('未定义') or t in ('White', 'Black')):
                    continue
                chain = ' → '.join(c['key'] for c in v['chain'][1:])
                op = next((c['opacity'] for c in v['chain'] if c.get('opacity')), None)
                rows.append((k, state_of(k), term(v) + (f'（Opacity {op}）' if op else ''), first['at'], chain))
        out.append(f'\n### {name}\n')
        if not rows:
            out.append('未在一手源 HighContrast 段中。\n')
            continue
        out.append('| 键 | 状态 | 高对比终端色 | 出处 | 经由 |\n|---|---|---|---|---|')
        for k, s, t, at, ch in rows:
            out.append(f'| `{k}` | {s} | {t} | `{at}` | {ch or "—"} |')
    out.append('\n### 无 UWP 对应或无笔刷\n')
    for n in NO_UWP:
        out.append(f'- {n}：未在一手源中。')
    open(sys.argv[2], 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')

if __name__ == '__main__':
    main()
