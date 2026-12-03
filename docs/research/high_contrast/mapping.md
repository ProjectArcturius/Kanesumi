# 高对比 · Kanesumi 控件 → 8 色逐键全表（生成物，勿手改）

> 由 `tools/hc_resolve.py` + `tools/hc_table.py` 生成，步骤见 `README.md` §6；规则归纳见 `README.md` §3。
> 出处：`A:<行>` = Windows SDK 10.0.26100.0 `…\UAP\10.0.26100.0\Generic\themeresources.xaml`；
> `C:<文件>:<行>` = microsoft-ui-xaml `v2.8.7`（`232a16e5`）`dev/<控件>/<文件>`。
> 「经由」列是从该键到终端色经过的中间键（不含首键）。粗体 = 8 个系统色之一（运行时注入，默认值见 `README.md` §2.2）。
> 已剔除：A 中 `*ThemeBrush`（Win8 遗留）与 `*Reveal*` 键；非颜色值（厚度、不透明度）见 `README.md` §4。

### MetroButton §1

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ButtonBackground` | Normal | **ButtonFace** | `A:2111` | SystemControlBackgroundBaseLowBrush |
| `ButtonBackgroundPointerOver` | PointerOver | **ButtonFace** | `A:2112` | SystemControlBackgroundBaseLowBrush |
| `ButtonBackgroundPressed` | Pressed | **ButtonFace** | `A:2113` | SystemControlBackgroundBaseMediumLowBrush |
| `ButtonBackgroundDisabled` | Disabled | **ButtonFace** | `A:2114` | SystemControlBackgroundBaseLowBrush |
| `ButtonForeground` | Normal | **ButtonText** | `A:2115` | SystemControlForegroundBaseHighBrush |
| `ButtonForegroundPointerOver` | PointerOver | **Highlight** | `A:2116` | SystemControlHighlightBaseHighBrush |
| `ButtonForegroundPressed` | Pressed | **Highlight** | `A:2117` | SystemControlHighlightBaseHighBrush |
| `ButtonForegroundDisabled` | Disabled | **GrayText** | `A:2118` | SystemControlDisabledBaseMediumLowBrush |
| `ButtonBorderBrush` | Normal | **ButtonText** | `A:2119` | SystemControlForegroundTransparentBrush |
| `ButtonBorderBrushPointerOver` | PointerOver | **Highlight** | `A:2120` | SystemControlHighlightBaseMediumLowBrush |
| `ButtonBorderBrushPressed` | Pressed | **Highlight** | `A:2121` | SystemControlHighlightTransparentBrush |
| `ButtonBorderBrushDisabled` | Disabled | **GrayText** | `A:2122` | SystemControlDisabledTransparentBrush |

### MetroIconButton §2

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `AppBarButtonBackground` | Normal | `Transparent` | `A:3637` | SystemControlTransparentBrush |
| `AppBarButtonBackgroundPointerOver` | PointerOver | **Highlight** | `A:3638` | SystemControlHighlightListLowBrush |
| `AppBarButtonBackgroundPressed` | Pressed | **Highlight** | `A:3639` | SystemControlHighlightListMediumBrush |
| `AppBarButtonBackgroundDisabled` | Disabled | `Transparent` | `A:3640` | SystemControlTransparentBrush |
| `AppBarButtonForeground` | Normal | **ButtonText** | `A:3641` | SystemControlForegroundBaseHighBrush |
| `AppBarButtonForegroundPointerOver` | PointerOver | **HighlightText** | `A:3642` | SystemControlHighlightAltBaseHighBrush |
| `AppBarButtonForegroundPressed` | Pressed | **HighlightText** | `A:3643` | SystemControlHighlightAltBaseHighBrush |
| `AppBarButtonForegroundDisabled` | Disabled | **GrayText** | `A:3644` | SystemControlDisabledBaseMediumLowBrush |
| `AppBarButtonBorderBrush` | Normal | **ButtonText** | `A:3645` | SystemControlForegroundTransparentBrush |
| `AppBarButtonBorderBrushPointerOver` | PointerOver | **Highlight** | `A:3646` | SystemControlHighlightTransparentBrush |
| `AppBarButtonBorderBrushPressed` | Pressed | **Highlight** | `A:3647` | SystemControlHighlightTransparentBrush |
| `AppBarButtonBorderBrushDisabled` | Disabled | **GrayText** | `A:3648` | SystemControlDisabledTransparentBrush |
| `AppBarButtonBackgroundSubMenuOpened` | SubMenuOpened | **Highlight** | `A:3903` | SystemControlHighlightListAccentLowBrush |
| `AppBarButtonForegroundSubMenuOpened` | SubMenuOpened | **HighlightText** | `A:3904` | SystemControlHighlightAltBaseHighBrush |
| `AppBarButtonBorderBrushSubMenuOpened` | SubMenuOpened | `Transparent` | `A:3906` | SystemControlTransparentBrush |

### MetroSwitch §3

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ToggleSwitchContentForeground` | Normal | **ButtonText** | `A:2255` | SystemControlForegroundBaseHighBrush |
| `ToggleSwitchContentForegroundDisabled` | Disabled | **GrayText** | `A:2256` | SystemControlDisabledBaseMediumLowBrush |
| `ToggleSwitchHeaderForeground` | Normal | **ButtonText** | `A:2257` | SystemControlForegroundBaseHighBrush |
| `ToggleSwitchHeaderForegroundDisabled` | Disabled | **GrayText** | `A:2258` | SystemControlDisabledBaseMediumLowBrush |
| `ToggleSwitchContainerBackground` | Normal | `Transparent` | `A:2259` | SystemControlTransparentBrush |
| `ToggleSwitchContainerBackgroundPointerOver` | PointerOver | `Transparent` | `A:2260` | SystemControlTransparentBrush |
| `ToggleSwitchContainerBackgroundPressed` | Pressed | `Transparent` | `A:2261` | SystemControlTransparentBrush |
| `ToggleSwitchContainerBackgroundDisabled` | Disabled | `Transparent` | `A:2262` | SystemControlTransparentBrush |
| `ToggleSwitchFillOff` | Normal | `Transparent` | `A:2263` | SystemControlTransparentBrush |
| `ToggleSwitchFillOffPointerOver` | PointerOver | `Transparent` | `A:2264` | SystemControlTransparentBrush |
| `ToggleSwitchFillOffPressed` | Pressed | **Highlight** | `A:2265` | SystemControlHighlightBaseMediumBrush |
| `ToggleSwitchFillOffDisabled` | Disabled | `Transparent` | `A:2266` | SystemControlTransparentBrush |
| `ToggleSwitchStrokeOff` | Normal | **ButtonText** | `A:2267` | SystemControlForegroundBaseMediumHighBrush |
| `ToggleSwitchStrokeOffPointerOver` | PointerOver | **Highlight** | `A:2268` | SystemControlHighlightBaseHighBrush |
| `ToggleSwitchStrokeOffPressed` | Pressed | **ButtonText** | `A:2269` | SystemControlForegroundBaseMediumHighBrush |
| `ToggleSwitchStrokeOffDisabled` | Disabled | **GrayText** | `A:2270` | SystemControlDisabledBaseMediumLowBrush |
| `ToggleSwitchFillOn` | Normal | **Highlight** | `A:2271` | SystemControlHighlightAccentBrush |
| `ToggleSwitchFillOnPointerOver` | PointerOver | **HighlightText** | `A:2272` | SystemControlHighlightAltListAccentHighBrush |
| `ToggleSwitchFillOnPressed` | Pressed | **Highlight** | `A:2273` | SystemControlHighlightBaseMediumBrush |
| `ToggleSwitchFillOnDisabled` | Disabled | **GrayText** | `A:2274` | SystemControlDisabledBaseLowBrush |
| `ToggleSwitchStrokeOn` | Normal | **Highlight** | `A:2275` | SystemControlHighlightBaseHighBrush |
| `ToggleSwitchStrokeOnPointerOver` | PointerOver | **Highlight** | `A:2276` | SystemControlHighlightListAccentHighBrush |
| `ToggleSwitchStrokeOnPressed` | Pressed | **Highlight** | `A:2277` | SystemControlHighlightBaseMediumBrush |
| `ToggleSwitchStrokeOnDisabled` | Disabled | **GrayText** | `A:2278` | SystemControlDisabledBaseMediumLowBrush |
| `ToggleSwitchKnobFillOff` | Normal | **ButtonText** | `A:2279` | SystemControlForegroundBaseMediumHighBrush |
| `ToggleSwitchKnobFillOffPointerOver` | PointerOver | **Highlight** | `A:2280` | SystemControlHighlightBaseHighBrush |
| `ToggleSwitchKnobFillOffPressed` | Pressed | **HighlightText** | `A:2281` | SystemControlHighlightAltChromeWhiteBrush |
| `ToggleSwitchKnobFillOffDisabled` | Disabled | **GrayText** | `A:2282` | SystemControlDisabledBaseMediumLowBrush |
| `ToggleSwitchKnobFillOn` | Normal | **HighlightText** | `A:2283` | SystemControlHighlightAltChromeWhiteBrush |
| `ToggleSwitchKnobFillOnPointerOver` | PointerOver | **Highlight** | `A:2284` | SystemControlHighlightChromeWhiteBrush |
| `ToggleSwitchKnobFillOnPressed` | Pressed | **HighlightText** | `A:2285` | SystemControlHighlightAltChromeWhiteBrush |
| `ToggleSwitchKnobFillOnDisabled` | Disabled | **Window** | `A:2286` | SystemControlPageBackgroundBaseLowBrush |

### MetroProgressBar §4

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ProgressBarForeground` | Normal | **Highlight** | `C:ProgressBar_themeresources.xaml:20` | — |
| `ProgressBarBackground` | Normal | **Window** | `C:ProgressBar_themeresources.xaml:21` | — |
| `ProgressBarBorderBrush` | Normal | **WindowText** | `C:ProgressBar_themeresources.xaml:22` | — |
| `ProgressBarPausedForegroundColor` | Normal | **WindowText** | `C:ProgressBar_themeresources.xaml:23` | — |
| `ProgressBarErrorForegroundColor` | Normal | **Hotlight** | `C:ProgressBar_themeresources.xaml:24` | — |

### MetroProgressRing §5

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ProgressRingForegroundThemeBrush` | Normal | **Highlight** | `C:ProgressRing_themeresources.xaml:19` | SystemControlHighlightAccentBrush |
| `ProgressRingBackgroundThemeBrush` | Normal | **ButtonFace** | `C:ProgressRing_themeresources.xaml:20` | SystemControlBackgroundBaseLowBrush |

### MetroTabRow §6（Pivot）

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `PivotHeaderBackground` | Normal | `Transparent` | `A:2657` | SystemControlTransparentBrush |
| `PivotHeaderItemBackgroundUnselected` | Unselected | `Transparent` | `A:2677` | SystemControlTransparentBrush |
| `PivotHeaderItemBackgroundUnselectedPointerOver` | UnselectedPointerOver | **Highlight** | `A:2678` | SystemControlHighlightTransparentBrush |
| `PivotHeaderItemBackgroundUnselectedPressed` | UnselectedPressed | **Highlight** | `A:2679` | SystemControlHighlightTransparentBrush |
| `PivotHeaderItemBackgroundSelected` | Selected | **Highlight** | `A:2680` | SystemControlHighlightTransparentBrush |
| `PivotHeaderItemBackgroundSelectedPointerOver` | SelectedPointerOver | **Highlight** | `A:2681` | SystemControlHighlightTransparentBrush |
| `PivotHeaderItemBackgroundSelectedPressed` | SelectedPressed | **Highlight** | `A:2682` | SystemControlHighlightTransparentBrush |
| `PivotHeaderItemBackgroundDisabled` | Disabled | `Transparent` | `A:2683` | SystemControlTransparentBrush |
| `PivotHeaderItemForegroundUnselected` | Unselected | **ButtonText** | `A:2684` | SystemControlForegroundBaseMediumBrush |
| `PivotHeaderItemForegroundUnselectedPointerOver` | UnselectedPointerOver | **HighlightText** | `A:2685` | SystemControlHighlightAltBaseMediumHighBrush |
| `PivotHeaderItemForegroundUnselectedPressed` | UnselectedPressed | **HighlightText** | `A:2686` | SystemControlHighlightAltBaseMediumHighBrush |
| `PivotHeaderItemForegroundSelected` | Selected | **HighlightText** | `A:2687` | SystemControlHighlightAltBaseHighBrush |
| `PivotHeaderItemForegroundSelectedPointerOver` | SelectedPointerOver | **HighlightText** | `A:2688` | SystemControlHighlightAltBaseMediumHighBrush |
| `PivotHeaderItemForegroundSelectedPressed` | SelectedPressed | **HighlightText** | `A:2689` | SystemControlHighlightAltBaseMediumHighBrush |
| `PivotHeaderItemForegroundDisabled` | Disabled | **GrayText** | `A:2690` | SystemControlDisabledBaseMediumLowBrush |
| `PivotHeaderItemFocusPipeFill` | Normal | **HighlightText** | `A:2691` | SystemControlHighlightAltAccentBrush |
| `PivotHeaderItemSelectedPipeFill` | Selected | **HighlightText** | `A:2692` | SystemControlHighlightAltAccentBrush |
| `PivotHeaderBackgroundSelectedBrush` | Selected | **Highlight** | `A:3079` | — |
| `PivotHeaderBackgroundUnselectedBrush` | Unselected | **Highlight** | `A:3080` | — |
| `PivotHeaderForegroundSelectedBrush` | Selected | **HighlightText** | `A:3081` | — |
| `PivotHeaderForegroundUnselectedBrush` | Unselected | **Highlight** | `A:3082` | — |

### MetroList §7（ListViewItem）

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ListViewItemBackground` | Normal | `Transparent` | `A:3729` | SystemControlTransparentBrush |
| `ListViewItemBackgroundPointerOver` | PointerOver | **Highlight** | `A:3730` | SystemControlHighlightListLowBrush |
| `ListViewItemBackgroundPressed` | Pressed | **Highlight** | `A:3731` | SystemControlHighlightListMediumBrush |
| `ListViewItemBackgroundSelected` | Selected | **Highlight** | `A:3732` | SystemControlHighlightListAccentLowBrush |
| `ListViewItemBackgroundSelectedPointerOver` | SelectedPointerOver | **Highlight** | `A:3733` | SystemControlHighlightListAccentMediumBrush |
| `ListViewItemBackgroundSelectedPressed` | SelectedPressed | **Highlight** | `A:3734` | SystemControlHighlightListAccentHighBrush |
| `ListViewItemForeground` | Normal | **ButtonText** | `A:3735` | SystemControlForegroundBaseHighBrush |
| `ListViewItemForegroundPointerOver` | PointerOver | **HighlightText** | `A:3736` | SystemControlHighlightAltBaseHighBrush |
| `ListViewItemForegroundSelected` | Selected | **HighlightText** | `A:3737` | SystemControlHighlightAltBaseHighBrush |
| `ListViewItemFocusVisualPrimaryBrush` | Normal | **ButtonText** | `A:3738` | SystemControlFocusVisualPrimaryBrush |
| `ListViewItemFocusVisualSecondaryBrush` | Normal | **ButtonFace** | `A:3739` | SystemControlFocusVisualSecondaryBrush |
| `ListViewItemFocusBorderBrush` | Normal | **ButtonText** | `A:3740` | SystemControlForegroundAltHighBrush |
| `ListViewItemFocusSecondaryBorderBrush` | Normal | **ButtonText** | `A:3741` | SystemControlForegroundBaseHighBrush |
| `ListViewItemCheckBrush` | Normal | **ButtonText** | `A:3742` | SystemControlForegroundBaseMediumHighBrush |
| `ListViewItemCheckBoxBrush` | Normal | **ButtonText** | `A:3743` | SystemControlForegroundBaseMediumHighBrush |
| `ListViewItemDragBackground` | Normal | `Transparent` | `A:3744` | SystemControlTransparentBrush |
| `ListViewItemDragForeground` | Normal | **HighlightText** | `A:3745` | SystemControlHighlightAltChromeWhiteBrush |
| `ListViewItemPlaceholderBackground` | Normal | **GrayText** | `A:3746` | SystemControlDisabledChromeDisabledHighBrush |

### MetroSelectorFlyout §8（ComboBox）

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ComboBoxItemForeground` | Normal | **ButtonText** | `A:2393` | SystemControlForegroundBaseHighBrush |
| `ComboBoxItemForegroundPressed` | Pressed | **HighlightText** | `A:2394` | SystemControlHighlightAltBaseHighBrush |
| `ComboBoxItemForegroundPointerOver` | PointerOver | **HighlightText** | `A:2395` | SystemControlHighlightAltBaseHighBrush |
| `ComboBoxItemForegroundDisabled` | Disabled | **GrayText** | `A:2396` | SystemControlDisabledBaseMediumLowBrush |
| `ComboBoxItemForegroundSelected` | Selected | **HighlightText** | `A:2397` | SystemControlHighlightAltBaseHighBrush |
| `ComboBoxItemForegroundSelectedUnfocused` | SelectedUnfocused | **HighlightText** | `A:2398` | SystemControlHighlightAltBaseHighBrush |
| `ComboBoxItemForegroundSelectedPressed` | SelectedPressed | **HighlightText** | `A:2399` | SystemControlHighlightAltBaseHighBrush |
| `ComboBoxItemForegroundSelectedPointerOver` | SelectedPointerOver | **HighlightText** | `A:2400` | SystemControlHighlightAltBaseHighBrush |
| `ComboBoxItemForegroundSelectedDisabled` | SelectedDisabled | **GrayText** | `A:2401` | SystemControlDisabledBaseMediumLowBrush |
| `ComboBoxItemBackground` | Normal | `Transparent` | `A:2402` | SystemControlTransparentBrush |
| `ComboBoxItemBackgroundPressed` | Pressed | **Highlight** | `A:2403` | SystemControlHighlightListMediumBrush |
| `ComboBoxItemBackgroundPointerOver` | PointerOver | **Highlight** | `A:2404` | SystemControlHighlightListLowBrush |
| `ComboBoxItemBackgroundDisabled` | Disabled | `Transparent` | `A:2405` | SystemControlTransparentBrush |
| `ComboBoxItemBackgroundSelected` | Selected | **Highlight** | `A:2406` | SystemControlHighlightListAccentLowBrush |
| `ComboBoxItemBackgroundSelectedUnfocused` | SelectedUnfocused | **Highlight** | `A:2407` | SystemControlHighlightListAccentLowBrush |
| `ComboBoxItemBackgroundSelectedPressed` | SelectedPressed | **Highlight** | `A:2408` | SystemControlHighlightListAccentHighBrush |
| `ComboBoxItemBackgroundSelectedPointerOver` | SelectedPointerOver | **Highlight** | `A:2409` | SystemControlHighlightListAccentMediumBrush |
| `ComboBoxItemBackgroundSelectedDisabled` | SelectedDisabled | `Transparent` | `A:2410` | SystemControlTransparentBrush |
| `ComboBoxItemBorderBrush` | Normal | `Transparent` | `A:2411` | SystemControlTransparentBrush |
| `ComboBoxItemBorderBrushPressed` | Pressed | `Transparent` | `A:2412` | SystemControlTransparentBrush |
| `ComboBoxItemBorderBrushPointerOver` | PointerOver | `Transparent` | `A:2413` | SystemControlTransparentBrush |
| `ComboBoxItemBorderBrushDisabled` | Disabled | `Transparent` | `A:2414` | SystemControlTransparentBrush |
| `ComboBoxItemBorderBrushSelected` | Selected | `Transparent` | `A:2415` | SystemControlTransparentBrush |
| `ComboBoxItemBorderBrushSelectedUnfocused` | SelectedUnfocused | `Transparent` | `A:2416` | SystemControlTransparentBrush |
| `ComboBoxItemBorderBrushSelectedPressed` | SelectedPressed | `Transparent` | `A:2417` | SystemControlTransparentBrush |
| `ComboBoxItemBorderBrushSelectedPointerOver` | SelectedPointerOver | `Transparent` | `A:2418` | SystemControlTransparentBrush |
| `ComboBoxItemBorderBrushSelectedDisabled` | SelectedDisabled | `Transparent` | `A:2419` | SystemControlTransparentBrush |
| `ComboBoxBackground` | Normal | **ButtonFace** | `A:2420` | SystemControlBackgroundAltMediumLowBrush |
| `ComboBoxBackgroundPointerOver` | PointerOver | **Window** | `A:2421` | SystemControlPageBackgroundAltMediumBrush |
| `ComboBoxBackgroundPressed` | Pressed | **ButtonFace** | `A:2422` | SystemControlBackgroundListMediumBrush |
| `ComboBoxBackgroundDisabled` | Disabled | **ButtonFace** | `A:2423` | SystemControlBackgroundBaseLowBrush |
| `ComboBoxBackgroundUnfocused` | Unfocused | **Highlight** | `A:2424` | SystemControlHighlightListAccentLowBrush |
| `ComboBoxBackgroundBorderBrushFocused` | Focused | **Highlight** | `A:2425` | SystemControlHighlightTransparentBrush |
| `ComboBoxBackgroundBorderBrushUnfocused` | Unfocused | **Highlight** | `A:2426` | SystemControlHighlightBaseMediumLowBrush |
| `ComboBoxForeground` | Normal | **ButtonText** | `A:2427` | SystemControlForegroundBaseHighBrush |
| `ComboBoxForegroundDisabled` | Disabled | **GrayText** | `A:2428` | SystemControlDisabledBaseMediumLowBrush |
| `ComboBoxForegroundFocused` | Focused | **HighlightText** | `A:2429` | SystemControlHighlightAltBaseHighBrush |
| `ComboBoxForegroundFocusedPressed` | Pressed | **HighlightText** | `A:2430` | SystemControlHighlightAltBaseHighBrush |
| `ComboBoxPlaceHolderForeground` | Normal | **WindowText** | `A:2431` | SystemControlPageTextBaseHighBrush |
| `ComboBoxPlaceHolderForegroundFocusedPressed` | Pressed | **HighlightText** | `A:2432` | SystemControlHighlightAltBaseHighBrush |
| `ComboBoxBorderBrush` | Normal | **ButtonText** | `A:2433` | SystemControlForegroundBaseMediumLowBrush |
| `ComboBoxBorderBrushPointerOver` | PointerOver | **Highlight** | `A:2434` | SystemControlHighlightBaseMediumBrush |
| `ComboBoxBorderBrushPressed` | Pressed | **Highlight** | `A:2435` | SystemControlHighlightBaseMediumLowBrush |
| `ComboBoxBorderBrushDisabled` | Disabled | **GrayText** | `A:2436` | SystemControlDisabledBaseLowBrush |
| `ComboBoxDropDownBackgroundPointerOver` | PointerOver | **Window** | `A:2437` | SystemControlPageBackgroundAltMediumBrush |
| `ComboBoxDropDownBackgroundPointerPressed` | Pressed | **ButtonFace** | `A:2438` | SystemControlBackgroundListMediumBrush |
| `ComboBoxFocusedDropDownBackgroundPointerOver` | PointerOver | **Window** | `A:2439` | SystemControlPageBackgroundAltMediumBrush |
| `ComboBoxFocusedDropDownBackgroundPointerPressed` | Pressed | **ButtonFace** | `A:2440` | SystemControlBackgroundListMediumBrush |
| `ComboBoxDropDownGlyphForeground` | Normal | **ButtonText** | `A:2441` | SystemControlForegroundBaseMediumHighBrush |
| `ComboBoxEditableDropDownGlyphForeground` | Normal | **ButtonText** | `A:2442` | SystemControlForegroundBaseMediumHighBrush |
| `ComboBoxDropDownGlyphForegroundDisabled` | Disabled | **GrayText** | `A:2443` | SystemControlDisabledBaseMediumLowBrush |
| `ComboBoxDropDownGlyphForegroundFocused` | Focused | **HighlightText** | `A:2444` | SystemControlHighlightAltBaseMediumHighBrush |
| `ComboBoxDropDownGlyphForegroundFocusedPressed` | Pressed | **HighlightText** | `A:2445` | SystemControlHighlightAltBaseMediumHighBrush |
| `ComboBoxDropDownBackground` | Normal | **ButtonFace** | `A:2446` | SystemControlBackgroundChromeMediumLowBrush |
| `ComboBoxDropDownForeground` | Normal | **ButtonText** | `A:2447` | SystemControlForegroundBaseHighBrush |
| `ComboBoxDropDownBorderBrush` | Normal | **ButtonText** | `A:2448` | SystemControlForegroundChromeHighBrush |
| `ComboBoxLightDismissOverlayBackground` | Normal | **Window**（Opacity 0.6） | `A:2719` | SystemControlPageBackgroundMediumAltMediumBrush |

### MetroDropdownMenu / MetroContextMenu §8（MenuFlyout）

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ToggleMenuFlyoutItemBackground` | Normal | `Transparent` | `A:2640` | SystemControlTransparentBrush |
| `ToggleMenuFlyoutItemBackgroundPointerOver` | PointerOver | **Highlight** | `A:2641` | SystemControlHighlightListLowBrush |
| `ToggleMenuFlyoutItemBackgroundPressed` | Pressed | **Highlight** | `A:2642` | SystemControlHighlightListMediumBrush |
| `ToggleMenuFlyoutItemBackgroundDisabled` | Disabled | `Transparent` | `A:2643` | SystemControlTransparentBrush |
| `ToggleMenuFlyoutItemForeground` | Normal | **ButtonText** | `A:2644` | SystemControlForegroundBaseHighBrush |
| `ToggleMenuFlyoutItemForegroundPointerOver` | PointerOver | **HighlightText** | `A:2645` | SystemControlHighlightAltBaseHighBrush |
| `ToggleMenuFlyoutItemForegroundPressed` | Pressed | **HighlightText** | `A:2646` | SystemControlHighlightAltBaseHighBrush |
| `ToggleMenuFlyoutItemForegroundDisabled` | Disabled | **GrayText** | `A:2647` | SystemControlDisabledBaseMediumLowBrush |
| `ToggleMenuFlyoutItemKeyboardAcceleratorTextForeground` | Normal | **ButtonText** | `A:2648` | SystemControlForegroundBaseMediumBrush |
| `ToggleMenuFlyoutItemKeyboardAcceleratorTextForegroundPointerOver` | PointerOver | **HighlightText** | `A:2649` | SystemControlHighlightAltBaseMediumBrush |
| `ToggleMenuFlyoutItemKeyboardAcceleratorTextForegroundPressed` | Pressed | **HighlightText** | `A:2650` | SystemControlHighlightAltBaseMediumBrush |
| `ToggleMenuFlyoutItemKeyboardAcceleratorTextForegroundDisabled` | Disabled | **GrayText** | `A:2651` | SystemControlDisabledBaseMediumLowBrush |
| `ToggleMenuFlyoutItemCheckGlyphForeground` | Normal | **ButtonText** | `A:2652` | SystemControlForegroundBaseMediumHighBrush |
| `ToggleMenuFlyoutItemCheckGlyphForegroundPointerOver` | PointerOver | **HighlightText** | `A:2653` | SystemControlHighlightAltBaseHighBrush |
| `ToggleMenuFlyoutItemCheckGlyphForegroundPressed` | Pressed | **HighlightText** | `A:2654` | SystemControlHighlightAltBaseHighBrush |
| `ToggleMenuFlyoutItemCheckGlyphForegroundDisabled` | Disabled | **GrayText** | `A:2655` | SystemControlDisabledBaseMediumLowBrush |
| `MenuFlyoutPresenterBackground` | Normal | **ButtonFace** | `A:3504` | SystemControlBackgroundChromeMediumLowBrush |
| `MenuFlyoutPresenterBorderBrush` | Normal | **ButtonText** | `A:3505` | SystemControlTransientBorderBrush → SystemControlForegroundChromeHighBrush |
| `MenuFlyoutItemBackground` | Normal | `Transparent` | `A:3506` | SystemControlTransparentBrush |
| `MenuFlyoutItemBackgroundPointerOver` | PointerOver | **Highlight** | `A:3507` | SystemControlHighlightListLowBrush |
| `MenuFlyoutItemBackgroundPressed` | Pressed | **Highlight** | `A:3508` | SystemControlHighlightListMediumBrush |
| `MenuFlyoutItemBackgroundDisabled` | Disabled | `Transparent` | `A:3509` | SystemControlTransparentBrush |
| `MenuFlyoutItemForeground` | Normal | **ButtonText** | `A:3510` | SystemControlForegroundBaseHighBrush |
| `MenuFlyoutItemForegroundPointerOver` | PointerOver | **HighlightText** | `A:3511` | SystemControlHighlightAltBaseHighBrush |
| `MenuFlyoutItemForegroundPressed` | Pressed | **HighlightText** | `A:3512` | SystemControlHighlightAltBaseHighBrush |
| `MenuFlyoutItemForegroundDisabled` | Disabled | **GrayText** | `A:3513` | SystemControlDisabledBaseMediumLowBrush |
| `MenuFlyoutSubItemBackground` | Normal | `Transparent` | `A:3514` | SystemControlTransparentBrush |
| `MenuFlyoutSubItemBackgroundPointerOver` | PointerOver | **Highlight** | `A:3515` | SystemControlHighlightListLowBrush |
| `MenuFlyoutSubItemBackgroundPressed` | Pressed | **Highlight** | `A:3516` | SystemControlHighlightListAccentHighBrush |
| `MenuFlyoutSubItemBackgroundSubMenuOpened` | SubMenuOpened | **Highlight** | `A:3517` | SystemControlHighlightListAccentLowBrush |
| `MenuFlyoutSubItemBackgroundDisabled` | Disabled | `Transparent` | `A:3518` | SystemControlTransparentBrush |
| `MenuFlyoutSubItemForeground` | Normal | **ButtonText** | `A:3519` | SystemControlForegroundBaseHighBrush |
| `MenuFlyoutSubItemForegroundPointerOver` | PointerOver | **HighlightText** | `A:3520` | SystemControlHighlightAltBaseHighBrush |
| `MenuFlyoutSubItemForegroundPressed` | Pressed | **HighlightText** | `A:3521` | SystemControlHighlightAltBaseHighBrush |
| `MenuFlyoutSubItemForegroundSubMenuOpened` | SubMenuOpened | **HighlightText** | `A:3522` | SystemControlHighlightAltBaseHighBrush |
| `MenuFlyoutSubItemForegroundDisabled` | Disabled | **GrayText** | `A:3523` | SystemControlDisabledBaseMediumLowBrush |
| `MenuFlyoutSubItemChevron` | Normal | **ButtonText** | `A:3524` | SystemControlForegroundBaseMediumHighBrush |
| `MenuFlyoutSubItemChevronPointerOver` | PointerOver | **HighlightText** | `A:3525` | SystemControlHighlightAltBaseHighBrush |
| `MenuFlyoutSubItemChevronPressed` | Pressed | **HighlightText** | `A:3526` | SystemControlHighlightAltBaseHighBrush |
| `MenuFlyoutSubItemChevronSubMenuOpened` | SubMenuOpened | **HighlightText** | `A:3527` | SystemControlHighlightAltBaseHighBrush |
| `MenuFlyoutSubItemChevronDisabled` | Disabled | **GrayText** | `A:3528` | SystemControlDisabledBaseMediumLowBrush |
| `MenuFlyoutLightDismissOverlayBackground` | Normal | **Window**（Opacity 0.6） | `A:3529` | SystemControlPageBackgroundMediumAltMediumBrush |
| `MenuFlyoutItemKeyboardAcceleratorTextForeground` | Normal | **ButtonText** | `A:3860` | SystemControlForegroundBaseMediumBrush |
| `MenuFlyoutItemKeyboardAcceleratorTextForegroundPointerOver` | PointerOver | **HighlightText** | `A:3861` | SystemControlHighlightAltBaseMediumBrush |
| `MenuFlyoutItemKeyboardAcceleratorTextForegroundPressed` | Pressed | **HighlightText** | `A:3862` | SystemControlHighlightAltBaseMediumBrush |
| `MenuFlyoutItemKeyboardAcceleratorTextForegroundDisabled` | Disabled | **GrayText** | `A:3863` | SystemControlDisabledBaseMediumLowBrush |

### MetroDialog §9（ContentDialog）

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ContentDialogForeground` | Normal | **WindowText** | `A:2465` | SystemControlPageTextBaseHighBrush |
| `ContentDialogBackground` | Normal | **Window** | `A:2466` | SystemControlPageBackgroundAltHighBrush |
| `ContentDialogBorderBrush` | Normal | **ButtonText** | `A:2467` | SystemControlForegroundAccentBrush |
| `ContentDialogContentForegroundBrush` | Normal | `Black` | `A:3015` | — |

### MetroMenuBar §8.5

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `MenuBarBackground` | Normal | `Transparent` | `A:3627` | SystemControlTransparentBrush |
| `MenuBarItemBackground` | Normal | `Transparent` | `A:3628` | SystemControlTransparentBrush |
| `MenuBarItemBackgroundPointerOver` | PointerOver | **ButtonFace** | `A:3629` | SystemControlBackgroundListLowBrush |
| `MenuBarItemBackgroundPressed` | Pressed | **ButtonFace** | `A:3630` | SystemControlBackgroundListMediumBrush |
| `MenuBarItemBackgroundSelected` | Selected | **ButtonFace** | `A:3631` | SystemControlBackgroundListMediumBrush |
| `MenuBarItemBorderBrush` | Normal | **ButtonText** | `A:3633` | SystemControlForegroundBaseMediumLowBrush |
| `MenuBarItemBorderBrushPointerOver` | PointerOver | **Highlight** | `A:3634` | SystemControlHighlightBaseMediumBrush |
| `MenuBarItemBorderBrushPressed` | Pressed | **Highlight** | `A:3635` | SystemControlHighlightBaseMediumLowBrush |
| `MenuBarItemBorderBrushSelected` | Selected | **Highlight** | `A:3636` | SystemControlHighlightBaseMediumLowBrush |
| `MenuBarBackground` | Normal | `Transparent` | `C:MenuBar_themeresources.xaml:46` | SystemControlTransparentBrush |
| `MenuBarItemBackground` | Normal | `Transparent` | `C:MenuBar_themeresources.xaml:48` | SystemControlTransparentBrush |
| `MenuBarItemBackgroundPointerOver` | PointerOver | **ButtonFace** | `C:MenuBar_themeresources.xaml:49` | SystemControlBackgroundListLowBrush |
| `MenuBarItemBackgroundPressed` | Pressed | **ButtonFace** | `C:MenuBar_themeresources.xaml:50` | SystemControlBackgroundListMediumBrush |
| `MenuBarItemBackgroundSelected` | Selected | **ButtonFace** | `C:MenuBar_themeresources.xaml:51` | SystemControlBackgroundListMediumBrush |
| `MenuBarItemBorderBrush` | Normal | **ButtonText** | `C:MenuBar_themeresources.xaml:55` | SystemControlForegroundBaseMediumLowBrush |
| `MenuBarItemBorderBrushPointerOver` | PointerOver | **Highlight** | `C:MenuBar_themeresources.xaml:56` | SystemControlHighlightBaseMediumBrush |
| `MenuBarItemBorderBrushPressed` | Pressed | **Highlight** | `C:MenuBar_themeresources.xaml:57` | SystemControlHighlightBaseMediumLowBrush |
| `MenuBarItemBorderBrushSelected` | Selected | **Highlight** | `C:MenuBar_themeresources.xaml:58` | SystemControlHighlightBaseMediumLowBrush |

### MetroInfoBar §12

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `InfoBarErrorSeverityBackgroundBrush` | Normal | **Window** | `C:InfoBar_themeresources.xaml:59` | SystemColorWindowColorBrush |
| `InfoBarWarningSeverityBackgroundBrush` | Normal | **Window** | `C:InfoBar_themeresources.xaml:60` | SystemColorWindowColorBrush |
| `InfoBarSuccessSeverityBackgroundBrush` | Normal | **Window** | `C:InfoBar_themeresources.xaml:61` | SystemColorWindowColorBrush |
| `InfoBarInformationalSeverityBackgroundBrush` | Normal | **Window** | `C:InfoBar_themeresources.xaml:62` | SystemColorWindowColorBrush |
| `InfoBarErrorSeverityIconBackground` | Normal | **Highlight** | `C:InfoBar_themeresources.xaml:64` | SystemColorHighlightColorBrush |
| `InfoBarWarningSeverityIconBackground` | Normal | **Highlight** | `C:InfoBar_themeresources.xaml:65` | SystemColorHighlightColorBrush |
| `InfoBarSuccessSeverityIconBackground` | Normal | **Highlight** | `C:InfoBar_themeresources.xaml:66` | SystemColorHighlightColorBrush |
| `InfoBarInformationalSeverityIconBackground` | Normal | **Highlight** | `C:InfoBar_themeresources.xaml:67` | SystemColorHighlightColorBrush |
| `InfoBarErrorSeverityIconForeground` | Normal | **HighlightText** | `C:InfoBar_themeresources.xaml:69` | SystemColorHighlightTextColorBrush |
| `InfoBarWarningSeverityIconForeground` | Normal | **HighlightText** | `C:InfoBar_themeresources.xaml:70` | SystemColorHighlightTextColorBrush |
| `InfoBarSuccessSeverityIconForeground` | Normal | **HighlightText** | `C:InfoBar_themeresources.xaml:71` | SystemColorHighlightTextColorBrush |
| `InfoBarInformationalSeverityIconForeground` | Normal | **HighlightText** | `C:InfoBar_themeresources.xaml:72` | SystemColorHighlightTextColorBrush |
| `InfoBarTitleForeground` | Normal | **WindowText** | `C:InfoBar_themeresources.xaml:74` | SystemColorWindowTextColorBrush |
| `InfoBarMessageForeground` | Normal | **WindowText** | `C:InfoBar_themeresources.xaml:75` | SystemColorWindowTextColorBrush |
| `InfoBarHyperlinkButtonForeground` | Normal | **Hotlight** | `C:InfoBar_themeresources.xaml:76` | SystemColorHotlightColorBrush |
| `InfoBarBorderBrush` | Normal | **ButtonText** | `C:InfoBar_themeresources.xaml:78` | SystemControlTransientBorderBrush → SystemControlForegroundChromeHighBrush |

### MetroExpander §13

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ExpanderHeaderBackground` | Normal | **ButtonFace** | `C:Expander_themeresources.xaml:76` | SystemColorButtonFaceColorBrush |
| `ExpanderHeaderForeground` | Normal | **ButtonText** | `C:Expander_themeresources.xaml:77` | SystemColorButtonTextColorBrush |
| `ExpanderHeaderForegroundPointerOver` | PointerOver | **Highlight** | `C:Expander_themeresources.xaml:78` | SystemColorHighlightColorBrush |
| `ExpanderHeaderForegroundPressed` | Pressed | **Highlight** | `C:Expander_themeresources.xaml:79` | SystemColorHighlightColorBrush |
| `ExpanderHeaderBorderBrush` | Normal | **ButtonText** | `C:Expander_themeresources.xaml:80` | SystemColorButtonTextColorBrush |
| `ExpanderHeaderBorderPointerOverBrush` | PointerOver | **Highlight** | `C:Expander_themeresources.xaml:81` | SystemColorHighlightColorBrush |
| `ExpanderHeaderBorderPressedBrush` | Pressed | **Highlight** | `C:Expander_themeresources.xaml:82` | SystemColorHighlightColorBrush |
| `ExpanderHeaderDisabledForeground` | Disabled | **GrayText** | `C:Expander_themeresources.xaml:83` | TextFillColorDisabledBrush |
| `ExpanderHeaderDisabledBorderBrush` | Disabled | **GrayText** | `C:Expander_themeresources.xaml:84` | TextFillColorDisabledBrush |
| `ExpanderChevronBackground` | Normal | **ButtonFace** | `C:Expander_themeresources.xaml:87` | SystemColorButtonFaceColorBrush |
| `ExpanderChevronPointerOverBackground` | PointerOver | `Transparent` | `C:Expander_themeresources.xaml:88` | SystemControlTransparentBrush |
| `ExpanderChevronPressedBackground` | Pressed | `Transparent` | `C:Expander_themeresources.xaml:89` | SystemControlTransparentBrush |
| `ExpanderChevronForeground` | Normal | **ButtonText** | `C:Expander_themeresources.xaml:90` | SystemColorButtonTextColorBrush |
| `ExpanderChevronPointerOverForeground` | PointerOver | **Highlight** | `C:Expander_themeresources.xaml:91` | SystemColorHighlightColorBrush |
| `ExpanderChevronPressedForeground` | Pressed | **Highlight** | `C:Expander_themeresources.xaml:92` | SystemColorHighlightColorBrush |
| `ExpanderChevronBorderBrush` | Normal | **ButtonText** | `C:Expander_themeresources.xaml:93` | SystemColorButtonTextColorBrush |
| `ExpanderChevronBorderPointerOverBrush` | PointerOver | **Highlight** | `C:Expander_themeresources.xaml:94` | SystemColorHighlightColorBrush |
| `ExpanderChevronBorderPressedBrush` | Pressed | **Highlight** | `C:Expander_themeresources.xaml:95` | SystemColorHighlightColorBrush |
| `ExpanderContentBackground` | Normal | **Window** | `C:Expander_themeresources.xaml:99` | SystemColorWindowColorBrush |
| `ExpanderContentBorderBrush` | Normal | **WindowText** | `C:Expander_themeresources.xaml:100` | SystemColorWindowTextColorBrush |

### MetroInfoBadge §14

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `InfoBadgeForeground` | Normal | **HighlightText** | `C:InfoBadge_themeresources.xaml:42` | SystemControlHighlightAltChromeWhiteBrush |
| `InfoBadgeBackground` | Normal | **Highlight** | `C:InfoBadge_themeresources.xaml:43` | SystemControlHighlightAccentBrush |

### MetroPipsPager §15

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `PipsPagerSelectionIndicatorBackground` | Normal | **ButtonFace** | `C:PipsPager_themeresources.xaml:70` | SystemColorButtonFaceColorBrush |
| `PipsPagerSelectionIndicatorBackgroundPointerOver` | PointerOver | **Highlight** | `C:PipsPager_themeresources.xaml:71` | SystemColorHighlightColorBrush |
| `PipsPagerSelectionIndicatorBackgroundPressed` | Pressed | **Highlight** | `C:PipsPager_themeresources.xaml:72` | SystemColorHighlightColorBrush |
| `PipsPagerSelectionIndicatorBackgroundSelected` | Selected | **Highlight** | `C:PipsPager_themeresources.xaml:73` | SystemColorHighlightColorBrush |
| `PipsPagerSelectionIndicatorBackgroundDisabled` | Disabled | **ButtonFace** | `C:PipsPager_themeresources.xaml:74` | SystemColorButtonFaceColorBrush |
| `PipsPagerSelectionIndicatorBorderBrush` | Normal | **ButtonFace** | `C:PipsPager_themeresources.xaml:75` | SystemColorButtonFaceColorBrush |
| `PipsPagerSelectionIndicatorBorderBrushPointerOver` | PointerOver | **Highlight** | `C:PipsPager_themeresources.xaml:76` | SystemColorHighlightColorBrush |
| `PipsPagerSelectionIndicatorBorderBrushPressed` | Pressed | **Highlight** | `C:PipsPager_themeresources.xaml:77` | SystemColorHighlightColorBrush |
| `PipsPagerSelectionIndicatorBorderBrushSelected` | Selected | **Highlight** | `C:PipsPager_themeresources.xaml:78` | SystemColorHighlightColorBrush |
| `PipsPagerSelectionIndicatorBorderBrushDisabled` | Disabled | **ButtonFace** | `C:PipsPager_themeresources.xaml:79` | SystemColorButtonFaceColorBrush |
| `PipsPagerSelectionIndicatorForeground` | Normal | **ButtonText** | `C:PipsPager_themeresources.xaml:80` | SystemColorButtonTextColorBrush |
| `PipsPagerSelectionIndicatorForegroundPointerOver` | PointerOver | **HighlightText** | `C:PipsPager_themeresources.xaml:81` | SystemColorHighlightTextColorBrush |
| `PipsPagerSelectionIndicatorForegroundPressed` | Pressed | **HighlightText** | `C:PipsPager_themeresources.xaml:82` | SystemColorHighlightTextColorBrush |
| `PipsPagerSelectionIndicatorForegroundSelected` | Selected | **HighlightText** | `C:PipsPager_themeresources.xaml:83` | SystemColorHighlightTextColorBrush |
| `PipsPagerSelectionIndicatorForegroundDisabled` | Disabled | **GrayText** | `C:PipsPager_themeresources.xaml:84` | SystemColorGrayTextColorBrush |
| `PipsPagerNavigationButtonBackground` | Normal | **ButtonFace** | `C:PipsPager_themeresources.xaml:85` | SystemColorButtonFaceColorBrush |
| `PipsPagerNavigationButtonBackgroundPointerOver` | PointerOver | **ButtonFace** | `C:PipsPager_themeresources.xaml:86` | SystemColorButtonFaceColorBrush |
| `PipsPagerNavigationButtonBackgroundPressed` | Pressed | **ButtonFace** | `C:PipsPager_themeresources.xaml:87` | SystemColorButtonFaceColorBrush |
| `PipsPagerNavigationButtonBackgroundDisabled` | Disabled | **ButtonFace** | `C:PipsPager_themeresources.xaml:88` | SystemColorButtonFaceColorBrush |
| `PipsPagerNavigationButtonBorderBrush` | Normal | **ButtonFace** | `C:PipsPager_themeresources.xaml:89` | SystemColorButtonFaceColorBrush |
| `PipsPagerNavigationButtonBorderBrushPointerOver` | PointerOver | **Highlight** | `C:PipsPager_themeresources.xaml:90` | SystemColorHighlightColorBrush |
| `PipsPagerNavigationButtonBorderBrushPressed` | Pressed | **Highlight** | `C:PipsPager_themeresources.xaml:91` | SystemColorHighlightColorBrush |
| `PipsPagerNavigationButtonBorderBrushDisabled` | Disabled | **ButtonFace** | `C:PipsPager_themeresources.xaml:92` | SystemColorButtonFaceColorBrush |
| `PipsPagerNavigationButtonForeground` | Normal | **ButtonText** | `C:PipsPager_themeresources.xaml:93` | SystemColorButtonTextColorBrush |
| `PipsPagerNavigationButtonForegroundPointerOver` | PointerOver | **Highlight** | `C:PipsPager_themeresources.xaml:94` | SystemColorHighlightColorBrush |
| `PipsPagerNavigationButtonForegroundPressed` | Pressed | **Highlight** | `C:PipsPager_themeresources.xaml:95` | SystemColorHighlightColorBrush |
| `PipsPagerNavigationButtonForegroundDisabled` | Disabled | **GrayText** | `C:PipsPager_themeresources.xaml:96` | SystemColorGrayTextColorBrush |

### MetroPersonPicture §16

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `PersonPictureForegroundThemeBrush` | Normal | **ButtonText** | `C:PersonPicture_themeresources.xaml:37` | SystemControlForegroundBaseHighBrush |
| `PersonPictureEllipseBadgeForegroundThemeBrush` | Normal | **ButtonText** | `C:PersonPicture_themeresources.xaml:38` | — |
| `PersonPictureEllipseBadgeFillThemeBrush` | Normal | **ButtonFace** | `C:PersonPicture_themeresources.xaml:39` | — |
| `PersonPictureEllipseBadgeStrokeThemeBrush` | Normal | **ButtonText** | `C:PersonPicture_themeresources.xaml:40` | — |
| `PersonPictureEllipseFillThemeBrush` | Normal | **HighlightText** | `C:PersonPicture_themeresources.xaml:41` | SystemColorHighlightTextColorBrush |
| `PersonPictureEllipseFillStrokeBrush` | Normal | **WindowText** | `C:PersonPicture_themeresources.xaml:42` | CardStrokeColorDefaultBrush |

### MetroDropDownButton §17

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `DropDownButtonForegroundSecondary` | Normal | **ButtonText** | `C:DropDownButton_themeresources.xaml:22` | SystemColorButtonTextColorBrush |
| `DropDownButtonForegroundSecondaryPointerOver` | PointerOver | **Highlight** | `C:DropDownButton_themeresources.xaml:23` | SystemColorHighlightColorBrush |
| `DropDownButtonForegroundSecondaryPressed` | Pressed | **Highlight** | `C:DropDownButton_themeresources.xaml:24` | SystemColorHighlightColorBrush |

### MetroBreadcrumbBar §18

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `BreadcrumbBarNormalForegroundBrush` | Normal | **ButtonText** | `C:BreadcrumbBar_themeresources.xaml:97` | SystemColorButtonTextColorBrush |
| `BreadcrumbBarHoverForegroundBrush` | Hover | **Highlight** | `C:BreadcrumbBar_themeresources.xaml:98` | SystemColorHighlightColorBrush |
| `BreadcrumbBarPressedForegroundBrush` | Pressed | **Highlight** | `C:BreadcrumbBar_themeresources.xaml:99` | SystemColorHighlightColorBrush |
| `BreadcrumbBarDisabledForegroundBrush` | Disabled | **GrayText** | `C:BreadcrumbBar_themeresources.xaml:100` | SystemColorGrayTextColorBrush |
| `BreadcrumbBarFocusForegroundBrush` | Normal | **Highlight** | `C:BreadcrumbBar_themeresources.xaml:101` | SystemColorHighlightColorBrush |
| `BreadcrumbBarCurrentNormalForegroundBrush` | Normal | **ButtonText** | `C:BreadcrumbBar_themeresources.xaml:103` | SystemColorButtonTextColorBrush |
| `BreadcrumbBarCurrentHoverForegroundBrush` | Hover | **Highlight** | `C:BreadcrumbBar_themeresources.xaml:104` | SystemColorHighlightColorBrush |
| `BreadcrumbBarCurrentPressedForegroundBrush` | Pressed | **Highlight** | `C:BreadcrumbBar_themeresources.xaml:105` | SystemColorHighlightColorBrush |
| `BreadcrumbBarCurrentDisabledForegroundBrush` | Disabled | **GrayText** | `C:BreadcrumbBar_themeresources.xaml:106` | SystemColorGrayTextColorBrush |
| `BreadcrumbBarCurrentFocusForegroundBrush` | Normal | **Highlight** | `C:BreadcrumbBar_themeresources.xaml:107` | SystemColorHighlightColorBrush |
| `BreadcrumbBarEllipsisDropDownItemBackground` | Normal | `Transparent` | `C:BreadcrumbBar_themeresources.xaml:109` | SystemControlTransparentBrush |
| `BreadcrumbBarEllipsisDropDownItemBackgroundPointerOver` | PointerOver | `Transparent` | `C:BreadcrumbBar_themeresources.xaml:110` | SystemControlTransparentBrush |
| `BreadcrumbBarEllipsisDropDownItemBackgroundPressed` | Pressed | `Transparent` | `C:BreadcrumbBar_themeresources.xaml:111` | SystemControlTransparentBrush |
| `BreadcrumbBarEllipsisDropDownItemBackgroundDisabled` | Disabled | `Transparent` | `C:BreadcrumbBar_themeresources.xaml:112` | SystemControlTransparentBrush |
| `BreadcrumbBarEllipsisDropDownItemForegroundPointerOver` | PointerOver | **Highlight** | `C:BreadcrumbBar_themeresources.xaml:113` | SystemColorHighlightColorBrush |
| `BreadcrumbBarEllipsisDropDownItemForegroundPressed` | Pressed | **Highlight** | `C:BreadcrumbBar_themeresources.xaml:114` | SystemColorHighlightColorBrush |
| `BreadcrumbBarEllipsisDropDownItemForegroundDisabled` | Disabled | **GrayText** | `C:BreadcrumbBar_themeresources.xaml:115` | SystemColorGrayTextColorBrush |
| `BreadcrumbBarForegroundBrush` | Normal | **ButtonText** | `C:BreadcrumbBar_themeresources.xaml:117` | SystemColorButtonTextColorBrush |
| `BreadcrumbBarBackgroundBrush` | Normal | `Transparent` | `C:BreadcrumbBar_themeresources.xaml:118` | SystemControlTransparentBrush |
| `BreadcrumbBarBorderBrush` | Normal | `Transparent` | `C:BreadcrumbBar_themeresources.xaml:119` | SystemControlTransparentBrush |
| `BreadcrumbBarEllipsisFlyoutPresenterBackground` | Normal | **Window** | `C:BreadcrumbBar_themeresources.xaml:121` | SystemColorWindowColorBrush |
| `BreadcrumbBarEllipsisFlyoutPresenterBorderBrush` | Normal | **WindowText** | `C:BreadcrumbBar_themeresources.xaml:122` | SystemColorWindowTextColorBrush |

### MetroSplitButton §19

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `SplitButtonBackground` | Normal | **ButtonFace** | `C:SplitButton_themeresources.xaml:86` | SystemColorButtonFaceColorBrush |
| `SplitButtonBackgroundPointerOver` | PointerOver | **HighlightText** | `C:SplitButton_themeresources.xaml:87` | SystemColorHighlightTextColorBrush |
| `SplitButtonBackgroundPressed` | Pressed | **HighlightText** | `C:SplitButton_themeresources.xaml:88` | SystemColorHighlightTextColorBrush |
| `SplitButtonBackgroundDisabled` | Disabled | **Window** | `C:SplitButton_themeresources.xaml:89` | SystemColorWindowColorBrush |
| `SplitButtonBackgroundChecked` | Checked | **Highlight** | `C:SplitButton_themeresources.xaml:90` | SystemColorHighlightColorBrush |
| `SplitButtonBackgroundCheckedPointerOver` | CheckedPointerOver | **ButtonText** | `C:SplitButton_themeresources.xaml:91` | SystemColorButtonTextColorBrush |
| `SplitButtonBackgroundCheckedPressed` | CheckedPressed | **ButtonFace** | `C:SplitButton_themeresources.xaml:92` | SystemColorButtonFaceColorBrush |
| `SplitButtonBackgroundCheckedDisabled` | CheckedDisabled | **GrayText** | `C:SplitButton_themeresources.xaml:93` | SystemColorGrayTextColorBrush |
| `SplitButtonForeground` | Normal | **ButtonText** | `C:SplitButton_themeresources.xaml:95` | SystemColorButtonTextColorBrush |
| `SplitButtonForegroundPointerOver` | PointerOver | **Highlight** | `C:SplitButton_themeresources.xaml:96` | SystemColorHighlightColorBrush |
| `SplitButtonForegroundPressed` | Pressed | **Highlight** | `C:SplitButton_themeresources.xaml:97` | SystemColorHighlightColorBrush |
| `SplitButtonForegroundDisabled` | Disabled | **GrayText** | `C:SplitButton_themeresources.xaml:98` | SystemColorGrayTextColorBrush |
| `SplitButtonForegroundChecked` | Checked | **HighlightText** | `C:SplitButton_themeresources.xaml:99` | SystemColorHighlightTextColorBrush |
| `SplitButtonForegroundCheckedPointerOver` | CheckedPointerOver | **ButtonFace** | `C:SplitButton_themeresources.xaml:100` | SystemColorButtonFaceColorBrush |
| `SplitButtonForegroundCheckedPressed` | CheckedPressed | **ButtonText** | `C:SplitButton_themeresources.xaml:101` | SystemColorButtonTextColorBrush |
| `SplitButtonForegroundCheckedDisabled` | CheckedDisabled | **Window** | `C:SplitButton_themeresources.xaml:102` | SystemColorWindowColorBrush |
| `SplitButtonForegroundSecondary` | Normal | **ButtonText** | `C:SplitButton_themeresources.xaml:103` | SystemColorButtonTextColorBrush |
| `SplitButtonForegroundSecondaryPressed` | Pressed | **Highlight** | `C:SplitButton_themeresources.xaml:104` | SystemColorHighlightColorBrush |
| `SplitButtonBorderBrush` | Normal | **ButtonText** | `C:SplitButton_themeresources.xaml:106` | SystemControlForegroundTransparentBrush |
| `SplitButtonBorderBrushPointerOver` | PointerOver | **Highlight** | `C:SplitButton_themeresources.xaml:107` | SystemColorHighlightColorBrush |
| `SplitButtonBorderBrushPressed` | Pressed | **ButtonText** | `C:SplitButton_themeresources.xaml:108` | SystemColorButtonTextColorBrush |
| `SplitButtonBorderBrushDisabled` | Disabled | **GrayText** | `C:SplitButton_themeresources.xaml:109` | SystemControlDisabledTransparentBrush |
| `SplitButtonBorderBrushDivider` | Normal | **GrayText** | `C:SplitButton_themeresources.xaml:110` | SystemControlDisabledBaseMediumLowBrush |
| `SplitButtonBorderBrushChecked` | Checked | **ButtonText** | `C:SplitButton_themeresources.xaml:111` | SystemColorButtonTextColorBrush |
| `SplitButtonBorderBrushCheckedPointerOver` | CheckedPointerOver | **ButtonText** | `C:SplitButton_themeresources.xaml:112` | SystemColorButtonTextColorBrush |
| `SplitButtonBorderBrushCheckedPressed` | CheckedPressed | **ButtonFace** | `C:SplitButton_themeresources.xaml:113` | SystemColorButtonFaceColorBrush |
| `SplitButtonBorderBrushCheckedDisabled` | CheckedDisabled | **GrayText** | `C:SplitButton_themeresources.xaml:114` | SystemColorGrayTextColorBrush |
| `SplitButtonBorderBrushCheckedDivider` | Checked | **HighlightText** | `C:SplitButton_themeresources.xaml:115` | SystemColorHighlightTextColorBrush |
| `SplitButtonInAppBarUnfocusedPointerOver` | PointerOver | **ButtonFace** | `C:SplitButton_themeresources.xaml:118` | SystemColorButtonFaceColorBrush |

### MetroPagerControl §20

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `PagerControlSelectionIndicatorForeground` | Normal | **ButtonText** | `C:PagerControl_themeresources.xaml:30` | SystemControlForegroundAccentBrush |
| `PagerControlPageNavigationButtonBackgroundPointerOver` | PointerOver | **Highlight** | `C:PagerControl_themeresources.xaml:31` | SystemControlHighlightListLowBrush |
| `PagerControlPageNavigationButtonBackgroundPressed` | Pressed | **Highlight** | `C:PagerControl_themeresources.xaml:32` | SystemControlHighlightListMediumBrush |
| `PagerControlPageNavigationButtonBackgroundDisabled` | Disabled | `Transparent` | `C:PagerControl_themeresources.xaml:33` | SystemControlTransparentBrush |
| `PagerControlPageNavigationButtonForegroundPointerOver` | PointerOver | **HighlightText** | `C:PagerControl_themeresources.xaml:34` | SystemControlHighlightAltBaseHighBrush |
| `PagerControlPageNavigationButtonForegroundPressed` | Pressed | **HighlightText** | `C:PagerControl_themeresources.xaml:35` | SystemControlHighlightAltBaseHighBrush |
| `PagerControlPageNavigationButtonForegroundDisabled` | Disabled | **GrayText** | `C:PagerControl_themeresources.xaml:36` | SystemControlDisabledBaseMediumLowBrush |

### MetroRadioButtons §21

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `RadioButtonForeground` | Normal | **ButtonText** | `A:2123` | SystemControlForegroundBaseHighBrush |
| `RadioButtonForegroundPointerOver` | PointerOver | **ButtonText** | `A:2124` | SystemControlForegroundBaseHighBrush |
| `RadioButtonForegroundPressed` | Pressed | **ButtonText** | `A:2125` | SystemControlForegroundBaseHighBrush |
| `RadioButtonForegroundDisabled` | Disabled | **GrayText** | `A:2126` | SystemControlDisabledBaseMediumLowBrush |
| `RadioButtonBackground` | Normal | `Transparent` | `A:2127` | SystemControlTransparentBrush |
| `RadioButtonBackgroundPointerOver` | PointerOver | `Transparent` | `A:2128` | SystemControlTransparentBrush |
| `RadioButtonBackgroundPressed` | Pressed | `Transparent` | `A:2129` | SystemControlTransparentBrush |
| `RadioButtonBackgroundDisabled` | Disabled | `Transparent` | `A:2130` | SystemControlTransparentBrush |
| `RadioButtonBorderBrush` | Normal | `Transparent` | `A:2131` | SystemControlTransparentBrush |
| `RadioButtonBorderBrushPointerOver` | PointerOver | `Transparent` | `A:2132` | SystemControlTransparentBrush |
| `RadioButtonBorderBrushPressed` | Pressed | `Transparent` | `A:2133` | SystemControlTransparentBrush |
| `RadioButtonBorderBrushDisabled` | Disabled | `Transparent` | `A:2134` | SystemControlTransparentBrush |
| `RadioButtonOuterEllipseStroke` | Normal | **ButtonText** | `A:2135` | SystemControlForegroundBaseMediumHighBrush |
| `RadioButtonOuterEllipseStrokePointerOver` | PointerOver | **Highlight** | `A:2136` | SystemControlHighlightBaseHighBrush |
| `RadioButtonOuterEllipseStrokePressed` | Pressed | **Highlight** | `A:2137` | SystemControlHighlightBaseMediumBrush |
| `RadioButtonOuterEllipseStrokeDisabled` | Disabled | **GrayText** | `A:2138` | SystemControlDisabledBaseMediumLowBrush |
| `RadioButtonOuterEllipseFill` | Normal | `Transparent` | `A:2139` | SystemControlTransparentBrush |
| `RadioButtonOuterEllipseFillPointerOver` | PointerOver | `Transparent` | `A:2140` | SystemControlTransparentBrush |
| `RadioButtonOuterEllipseFillPressed` | Pressed | `Transparent` | `A:2141` | SystemControlTransparentBrush |
| `RadioButtonOuterEllipseFillDisabled` | Disabled | `Transparent` | `A:2142` | SystemControlTransparentBrush |
| `RadioButtonOuterEllipseCheckedStroke` | Checked | **Highlight** | `A:2143` | SystemControlHighlightAccentBrush |
| `RadioButtonOuterEllipseCheckedStrokePointerOver` | PointerOver | **Highlight** | `A:2144` | SystemControlHighlightAccentBrush |
| `RadioButtonOuterEllipseCheckedStrokePressed` | Pressed | **Highlight** | `A:2145` | SystemControlHighlightBaseMediumBrush |
| `RadioButtonOuterEllipseCheckedStrokeDisabled` | Disabled | **GrayText** | `A:2146` | SystemControlDisabledBaseMediumLowBrush |
| `RadioButtonOuterEllipseCheckedFill` | Checked | **HighlightText** | `A:2147` | SystemControlHighlightAltTransparentBrush |
| `RadioButtonOuterEllipseCheckedFillPointerOver` | PointerOver | **Highlight** | `A:2148` | SystemControlHighlightTransparentBrush |
| `RadioButtonOuterEllipseCheckedFillPressed` | Pressed | **Highlight** | `A:2149` | SystemControlHighlightTransparentBrush |
| `RadioButtonOuterEllipseCheckedFillDisabled` | Disabled | `Transparent` | `A:2150` | SystemControlTransparentBrush |
| `RadioButtonCheckGlyphFill` | Normal | **Highlight** | `A:2151` | SystemControlHighlightBaseMediumHighBrush |
| `RadioButtonCheckGlyphFillPointerOver` | PointerOver | **HighlightText** | `A:2152` | SystemControlHighlightAltBaseHighBrush |
| `RadioButtonCheckGlyphFillPressed` | Pressed | **HighlightText** | `A:2153` | SystemControlHighlightAltBaseMediumBrush |
| `RadioButtonCheckGlyphFillDisabled` | Disabled | **GrayText** | `A:2154` | SystemControlDisabledBaseMediumLowBrush |
| `RadioButtonCheckGlyphStroke` | Normal | `Transparent` | `A:2155` | SystemControlTransparentBrush |
| `RadioButtonCheckGlyphStrokePointerOver` | PointerOver | `Transparent` | `A:2156` | SystemControlTransparentBrush |
| `RadioButtonCheckGlyphStrokePressed` | Pressed | `Transparent` | `A:2157` | SystemControlTransparentBrush |
| `RadioButtonCheckGlyphStrokeDisabled` | Disabled | `Transparent` | `A:2158` | SystemControlTransparentBrush |
| `RadioButtonsHeaderForeground` | Normal | **ButtonText** | `C:RadioButtons_themeresources.xaml:16` | SystemControlForegroundBaseHighBrush |
| `RadioButtonsHeaderForegroundDisabled` | Disabled | **GrayText** | `C:RadioButtons_themeresources.xaml:17` | SystemControlDisabledBaseMediumLowBrush |

### MetroTitleBar §23

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `TitleBarForegroundBrush` | Normal | **WindowText** | `C:TitleBar_themeresources.xaml:49` | TextFillColorPrimaryBrush |
| `TitleBarDeactivatedForegroundBrush` | Normal | **WindowText** | `C:TitleBar_themeresources.xaml:50` | TextFillColorTertiaryBrush |
| `TitleBarButtonForegroundColor` | Normal | `#FF0000` | `C:TitleBar_themeresources.xaml:52` | TextFillColorPrimary |
| `TitleBarButtonHoverForegroundColor` | Hover | `#FF0000` | `C:TitleBar_themeresources.xaml:53` | TextFillColorPrimary |
| `TitleBarButtonPressedForegroundColor` | Pressed | `#FF0000` | `C:TitleBar_themeresources.xaml:54` | TextFillColorSecondary |
| `TitleBarButtonInactiveForegroundColor` | Normal | `#FF0000` | `C:TitleBar_themeresources.xaml:55` | TextFillColorTertiary |
| `TitleBarButtonBackgroundColor` | Normal | `#FF0000` | `C:TitleBar_themeresources.xaml:57` | SubtleFillColorTransparent |
| `TitleBarButtonHoverBackgroundColor` | Hover | `#FF0000` | `C:TitleBar_themeresources.xaml:58` | SubtleFillColorSecondary |
| `TitleBarButtonPressedBackgroundColor` | Pressed | `#FF0000` | `C:TitleBar_themeresources.xaml:59` | SubtleFillColorTertiary |

### MetroRatingControl §24

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `RatingControlUnselectedForeground` | Unselected | **ButtonText** | `A:3547` | SystemControlForegroundBaseLowBrush |
| `RatingControlSelectedForeground` | Selected | **Highlight** | `A:3548` | SystemControlHighlightAccentBrush |
| `RatingControlPlaceholderForeground` | Normal | **ButtonText** | `A:3549` | SystemControlForegroundBaseHighBrush |
| `RatingControlPointerOverPlaceholderForeground` | PointerOver | **ButtonText** | `A:3550` | SystemControlForegroundBaseMediumBrush |
| `RatingControlPointerOverUnselectedForeground` | PointerOver | **ButtonText** | `A:3551` | SystemControlForegroundBaseMediumBrush |
| `RatingControlPointerOverSelectedForeground` | PointerOver | **Highlight** | `A:3552` | SystemControlHighlightAccentBrush |
| `RatingControlDisabledSelectedForeground` | Disabled | **GrayText** | `A:3553` | — |
| `RatingControlCaptionForeground` | Normal | **ButtonText** | `A:3554` | SystemControlForegroundBaseMediumBrush |
| `RatingControlUnselectedForeground` | Unselected | **ButtonText** | `C:RatingControl_themeresources.xaml:32` | SystemControlForegroundBaseLowBrush |
| `RatingControlSelectedForeground` | Selected | **Highlight** | `C:RatingControl_themeresources.xaml:33` | SystemControlHighlightAccentBrush |
| `RatingControlPlaceholderForeground` | Normal | **ButtonText** | `C:RatingControl_themeresources.xaml:34` | SystemControlForegroundBaseHighBrush |
| `RatingControlPointerOverPlaceholderForeground` | PointerOver | **ButtonText** | `C:RatingControl_themeresources.xaml:35` | SystemControlForegroundBaseMediumBrush |
| `RatingControlPointerOverUnselectedForeground` | PointerOver | **ButtonText** | `C:RatingControl_themeresources.xaml:36` | SystemControlForegroundBaseMediumBrush |
| `RatingControlPointerOverSelectedForeground` | PointerOver | **Highlight** | `C:RatingControl_themeresources.xaml:37` | SystemControlHighlightAccentBrush |
| `RatingControlDisabledSelectedForeground` | Disabled | **GrayText** | `C:RatingControl_themeresources.xaml:38` | — |
| `RatingControlCaptionForeground` | Normal | **WindowText** | `C:RatingControl_themeresources.xaml:39` | TextFillColorSecondaryBrush |

### MetroTabView §25

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `TabViewBackground` | Normal | **ButtonFace** | `C:TabView_themeresources.xaml:171` | SystemColorButtonFaceColorBrush |
| `TabViewItemHeaderBackground` | Normal | **ButtonFace** | `C:TabView_themeresources.xaml:172` | SystemColorButtonFaceColorBrush |
| `TabViewItemHeaderBackgroundSelected` | Selected | **Window** | `C:TabView_themeresources.xaml:173` | SystemColorWindowColorBrush |
| `TabViewItemHeaderBackgroundPointerOver` | PointerOver | **Highlight** | `C:TabView_themeresources.xaml:174` | SystemColorHighlightColorBrush |
| `TabViewItemHeaderBackgroundPressed` | Pressed | **Highlight** | `C:TabView_themeresources.xaml:175` | SystemColorHighlightColorBrush |
| `TabViewItemHeaderBackgroundDisabled` | Disabled | **Window** | `C:TabView_themeresources.xaml:176` | SystemColorWindowColorBrush |
| `TabViewItemHeaderForeground` | Normal | **WindowText** | `C:TabView_themeresources.xaml:177` | SystemColorWindowTextColorBrush |
| `TabViewItemHeaderForegroundPressed` | Pressed | **HighlightText** | `C:TabView_themeresources.xaml:178` | SystemColorHighlightTextColorBrush |
| `TabViewItemHeaderForegroundSelected` | Selected | **Highlight** | `C:TabView_themeresources.xaml:179` | SystemColorHighlightColorBrush |
| `TabViewItemHeaderForegroundPointerOver` | PointerOver | **HighlightText** | `C:TabView_themeresources.xaml:180` | SystemColorHighlightTextColorBrush |
| `TabViewItemHeaderForegroundDisabled` | Disabled | **GrayText** | `C:TabView_themeresources.xaml:181` | SystemColorGrayTextColorBrush |
| `TabViewItemIconForeground` | Normal | **WindowText** | `C:TabView_themeresources.xaml:182` | SystemColorWindowTextColorBrush |
| `TabViewItemIconForegroundPressed` | Pressed | **HighlightText** | `C:TabView_themeresources.xaml:183` | SystemColorHighlightTextColorBrush |
| `TabViewItemIconForegroundSelected` | Selected | **Highlight** | `C:TabView_themeresources.xaml:184` | SystemColorHighlightColorBrush |
| `TabViewItemIconForegroundPointerOver` | PointerOver | **HighlightText** | `C:TabView_themeresources.xaml:185` | SystemColorHighlightTextColorBrush |
| `TabViewItemIconForegroundDisabled` | Disabled | **GrayText** | `C:TabView_themeresources.xaml:186` | SystemColorGrayTextColorBrush |
| `TabViewButtonBackground` | Normal | **ButtonFace** | `C:TabView_themeresources.xaml:187` | SystemColorButtonFaceColorBrush |
| `TabViewButtonBackgroundPressed` | Pressed | **Highlight** | `C:TabView_themeresources.xaml:188` | SystemColorHighlightColorBrush |
| `TabViewButtonBackgroundPointerOver` | PointerOver | **Highlight** | `C:TabView_themeresources.xaml:189` | SystemColorHighlightColorBrush |
| `TabViewButtonBackgroundDisabled` | Disabled | **Window** | `C:TabView_themeresources.xaml:190` | SystemColorWindowColorBrush |
| `TabViewButtonForeground` | Normal | **ButtonText** | `C:TabView_themeresources.xaml:191` | SystemColorButtonTextColorBrush |
| `TabViewButtonForegroundPressed` | Pressed | **HighlightText** | `C:TabView_themeresources.xaml:192` | SystemColorHighlightTextColorBrush |
| `TabViewButtonForegroundPointerOver` | PointerOver | **HighlightText** | `C:TabView_themeresources.xaml:193` | SystemColorHighlightTextColorBrush |
| `TabViewButtonForegroundDisabled` | Disabled | **GrayText** | `C:TabView_themeresources.xaml:194` | SystemColorGrayTextColorBrush |
| `TabViewButtonBorderBrush` | Normal | **ButtonText** | `C:TabView_themeresources.xaml:195` | SystemColorButtonTextColorBrush |
| `TabViewButtonBorderBrushPressed` | Pressed | **Highlight** | `C:TabView_themeresources.xaml:196` | SystemColorHighlightColorBrush |
| `TabViewButtonBorderBrushPointerOver` | PointerOver | **Highlight** | `C:TabView_themeresources.xaml:197` | SystemColorHighlightColorBrush |
| `TabViewButtonBorderBrushDisabled` | Disabled | **GrayText** | `C:TabView_themeresources.xaml:198` | SystemColorGrayTextColorBrush |
| `TabViewScrollButtonBackground` | Normal | **ButtonFace** | `C:TabView_themeresources.xaml:199` | SystemColorButtonFaceColorBrush |
| `TabViewScrollButtonBackgroundPressed` | Pressed | **Highlight** | `C:TabView_themeresources.xaml:200` | SystemColorHighlightColorBrush |
| `TabViewScrollButtonBackgroundPointerOver` | PointerOver | **Highlight** | `C:TabView_themeresources.xaml:201` | SystemColorHighlightColorBrush |
| `TabViewScrollButtonBackgroundDisabled` | Disabled | **Window** | `C:TabView_themeresources.xaml:202` | SystemColorWindowColorBrush |
| `TabViewScrollButtonForeground` | Normal | **ButtonText** | `C:TabView_themeresources.xaml:203` | SystemColorButtonTextColorBrush |
| `TabViewScrollButtonForegroundPressed` | Pressed | **HighlightText** | `C:TabView_themeresources.xaml:204` | SystemColorHighlightTextColorBrush |
| `TabViewScrollButtonForegroundPointerOver` | PointerOver | **HighlightText** | `C:TabView_themeresources.xaml:205` | SystemColorHighlightTextColorBrush |
| `TabViewScrollButtonForegroundDisabled` | Disabled | **GrayText** | `C:TabView_themeresources.xaml:206` | SystemColorGrayTextColorBrush |
| `TabViewScrollButtonBorderBrush` | Normal | **ButtonText** | `C:TabView_themeresources.xaml:207` | SystemColorButtonTextColorBrush |
| `TabViewScrollButtonBorderBrushPressed` | Pressed | **Highlight** | `C:TabView_themeresources.xaml:208` | SystemColorHighlightColorBrush |
| `TabViewScrollButtonBorderBrushPointerOver` | PointerOver | **Highlight** | `C:TabView_themeresources.xaml:209` | SystemColorHighlightColorBrush |
| `TabViewScrollButtonBorderBrushDisabled` | Disabled | **GrayText** | `C:TabView_themeresources.xaml:210` | SystemColorGrayTextColorBrush |
| `TabViewItemSeparator` | Normal | **WindowText** | `C:TabView_themeresources.xaml:211` | SystemColorWindowTextColorBrush |
| `TabViewItemHeaderCloseButtonBackground` | Normal | **ButtonFace** | `C:TabView_themeresources.xaml:212` | SystemColorButtonFaceColorBrush |
| `TabViewItemHeaderCloseButtonBackgroundPressed` | Pressed | **ButtonFace** | `C:TabView_themeresources.xaml:213` | SystemColorButtonFaceColorBrush |
| `TabViewItemHeaderCloseButtonBackgroundPointerOver` | PointerOver | **ButtonFace** | `C:TabView_themeresources.xaml:214` | SystemColorButtonFaceColorBrush |
| `TabViewItemHeaderPressedCloseButtonBackground` | Pressed | `Transparent` | `C:TabView_themeresources.xaml:215` | SubtleFillColorTransparentBrush |
| `TabViewItemHeaderPointerOverCloseButtonBackground` | PointerOver | `Transparent` | `C:TabView_themeresources.xaml:216` | SubtleFillColorTransparentBrush |
| `TabViewItemHeaderSelectedCloseButtonBackground` | Selected | `Transparent` | `C:TabView_themeresources.xaml:217` | SubtleFillColorTransparentBrush |
| `TabViewItemHeaderDisabledCloseButtonBackground` | Disabled | **Window** | `C:TabView_themeresources.xaml:218` | SystemColorWindowColorBrush |
| `TabViewItemHeaderCloseButtonForeground` | Normal | **ButtonText** | `C:TabView_themeresources.xaml:219` | SystemColorButtonTextColorBrush |
| `TabViewItemHeaderCloseButtonForegroundPressed` | Pressed | **ButtonText** | `C:TabView_themeresources.xaml:220` | SystemColorButtonTextColorBrush |
| `TabViewItemHeaderCloseButtonForegroundPointerOver` | PointerOver | **ButtonText** | `C:TabView_themeresources.xaml:221` | SystemColorButtonTextColorBrush |
| `TabViewItemHeaderPressedCloseButtonForeground` | Pressed | **HighlightText** | `C:TabView_themeresources.xaml:222` | SystemColorHighlightTextColorBrush |
| `TabViewItemHeaderPointerOverCloseButtonForeground` | PointerOver | **HighlightText** | `C:TabView_themeresources.xaml:223` | SystemColorHighlightTextColorBrush |
| `TabViewItemHeaderSelectedCloseButtonForeground` | Selected | **Highlight** | `C:TabView_themeresources.xaml:224` | SystemColorHighlightColorBrush |
| `TabViewItemHeaderDisabledCloseButtonForeground` | Disabled | **GrayText** | `C:TabView_themeresources.xaml:225` | SystemColorGrayTextColorBrush |
| `TabViewItemHeaderCloseButtonBorderBrush` | Normal | `Transparent` | `C:TabView_themeresources.xaml:226` | SubtleFillColorTransparentBrush |
| `TabViewItemHeaderCloseButtonBorderBrushPointerOver` | PointerOver | **ButtonText** | `C:TabView_themeresources.xaml:227` | SystemColorButtonTextColorBrush |
| `TabViewItemHeaderCloseButtonBorderBrushPressed` | Pressed | **ButtonText** | `C:TabView_themeresources.xaml:228` | SystemColorButtonTextColorBrush |
| `TabViewItemHeaderCloseButtonBorderBrushSelected` | Selected | **ButtonText** | `C:TabView_themeresources.xaml:229` | SystemColorButtonTextColorBrush |
| `TabViewItemHeaderCloseButtonBorderBrushDisabled` | Disabled | `Transparent` | `C:TabView_themeresources.xaml:230` | SubtleFillColorTransparentBrush |
| `TabViewButtonBackgroundActiveTab` | Normal | `Transparent` | `C:TabView_themeresources.xaml:233` | SubtleFillColorTransparentBrush |
| `TabViewButtonForegroundActiveTab` | Normal | **ButtonFace** | `C:TabView_themeresources.xaml:234` | SystemControlBackgroundBaseMediumBrush |
| `TabViewBorderBrush` | Normal | **Highlight** | `C:TabView_themeresources.xaml:236` | — |
| `TabViewItemBorderBrush` | Normal | `Transparent` | `C:TabView_themeresources.xaml:237` | SubtleFillColorTransparentBrush |

### MetroTeachingTip §26

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `TeachingTipBorderBrush` | Normal | **WindowText** | `C:TeachingTip_rs1_themeresources.xaml:54` | SystemColorWindowTextColorBrush |
| `TeachingTipTopHighlightBrush` | Normal | `Transparent` | `C:TeachingTip_rs1_themeresources.xaml:55` | — |
| `TeachingTipTransientBackground` | Normal | **Window** | `C:TeachingTip_rs1_themeresources.xaml:56` | SystemColorWindowColorBrush |
| `TeachingTipForegroundBrush` | Normal | **WindowText** | `C:TeachingTip_rs1_themeresources.xaml:57` | SystemColorWindowTextColorBrush |
| `TeachingTipBackgroundBrush` | Normal | **Window** | `C:TeachingTip_rs1_themeresources.xaml:58` | SystemColorWindowColorBrush |
| `TeachingTipTitleForegroundBrush` | Normal | **WindowText** | `C:TeachingTip_rs1_themeresources.xaml:59` | SystemColorWindowTextColorBrush |
| `TeachingTipSubtitleForegroundBrush` | Normal | **WindowText** | `C:TeachingTip_rs1_themeresources.xaml:60` | SystemColorWindowTextColorBrush |
| `TeachingTipAlternateCloseButtonBackground` | Normal | **ButtonFace** | `C:TeachingTip_rs1_themeresources.xaml:61` | SystemColorButtonFaceColorBrush |
| `TeachingTipAlternateCloseButtonBackgroundPointerOver` | PointerOver | **HighlightText** | `C:TeachingTip_rs1_themeresources.xaml:62` | SystemColorHighlightTextColorBrush |
| `TeachingTipAlternateCloseButtonBackgroundPressed` | Pressed | **HighlightText** | `C:TeachingTip_rs1_themeresources.xaml:63` | SystemColorHighlightTextColorBrush |
| `TeachingTipAlternateCloseButtonBackgroundDisabled` | Disabled | **ButtonFace** | `C:TeachingTip_rs1_themeresources.xaml:64` | SystemColorButtonFaceColorBrush |
| `TeachingTipAlternateCloseButtonForeground` | Normal | **ButtonText** | `C:TeachingTip_rs1_themeresources.xaml:65` | SystemColorButtonTextColorBrush |
| `TeachingTipAlternateCloseButtonForegroundPointerOver` | PointerOver | **Highlight** | `C:TeachingTip_rs1_themeresources.xaml:66` | SystemColorHighlightColorBrush |
| `TeachingTipAlternateCloseButtonForegroundPressed` | Pressed | **Highlight** | `C:TeachingTip_rs1_themeresources.xaml:67` | SystemColorHighlightColorBrush |
| `TeachingTipAlternateCloseButtonForegroundDisabled` | Disabled | **GrayText** | `C:TeachingTip_rs1_themeresources.xaml:68` | SystemColorGrayTextColorBrush |
| `TeachingTipAlternateCloseButtonBorderBrush` | Normal | **ButtonFace** | `C:TeachingTip_rs1_themeresources.xaml:69` | SystemColorButtonFaceColorBrush |
| `TeachingTipAlternateCloseButtonBorderBrushPointerOver` | PointerOver | **Highlight** | `C:TeachingTip_rs1_themeresources.xaml:70` | SystemColorHighlightColorBrush |
| `TeachingTipAlternateCloseButtonBorderBrushPressed` | Pressed | **HighlightText** | `C:TeachingTip_rs1_themeresources.xaml:71` | SystemColorHighlightTextColorBrush |
| `TeachingTipAlternateCloseButtonBorderBrushDisabled` | Disabled | **ButtonFace** | `C:TeachingTip_rs1_themeresources.xaml:72` | SystemColorButtonFaceColorBrush |

### MetroTreeView §27

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `TreeViewItemBackground` | Normal | `Transparent` | `A:3795` | SystemControlTransparentRevealBackgroundBrush |
| `TreeViewItemBackgroundPointerOver` | PointerOver | **Highlight** | `A:3796` | SystemControlHighlightListLowRevealBackgroundBrush |
| `TreeViewItemBackgroundPressed` | Pressed | **Highlight** | `A:3797` | SystemControlHighlightListMediumRevealBackgroundBrush |
| `TreeViewItemBackgroundDisabled` | Disabled | `Transparent` | `A:3798` | SystemControlTransparentBrush |
| `TreeViewItemBackgroundSelected` | Selected | **Highlight** | `A:3799` | SystemControlHighlightAccent3RevealBackgroundBrush |
| `TreeViewItemBackgroundSelectedPointerOver` | SelectedPointerOver | **Highlight** | `A:3800` | SystemControlHighlightAccent2RevealBackgroundBrush |
| `TreeViewItemBackgroundSelectedPressed` | SelectedPressed | **Highlight** | `A:3801` | SystemControlHighlightListMediumRevealBackgroundBrush |
| `TreeViewItemBackgroundSelectedDisabled` | SelectedDisabled | **GrayText** | `A:3802` | SystemControlDisabledBaseMediumLowBrush |
| `TreeViewItemForeground` | Normal | **ButtonText** | `A:3803` | SystemControlForegroundBaseHighBrush |
| `TreeViewItemForegroundPointerOver` | PointerOver | **HighlightText** | `A:3804` | SystemControlHighlightAltBaseHighBrush |
| `TreeViewItemForegroundPressed` | Pressed | **HighlightText** | `A:3805` | SystemControlHighlightAltBaseHighBrush |
| `TreeViewItemForegroundDisabled` | Disabled | **GrayText** | `A:3806` | SystemControlDisabledBaseMediumLowBrush |
| `TreeViewItemForegroundSelected` | Selected | **HighlightText** | `A:3807` | SystemControlHighlightAltBaseHighBrush |
| `TreeViewItemForegroundSelectedPointerOver` | SelectedPointerOver | **HighlightText** | `A:3808` | SystemControlHighlightAltBaseHighBrush |
| `TreeViewItemForegroundSelectedPressed` | SelectedPressed | **HighlightText** | `A:3809` | SystemControlHighlightAltBaseHighBrush |
| `TreeViewItemForegroundSelectedDisabled` | SelectedDisabled | **GrayText** | `A:3810` | SystemControlDisabledBaseMediumLowBrush |
| `TreeViewItemBorderBrush` | Normal | `Transparent` | `A:3811` | SystemControlTransparentBrush |
| `TreeViewItemBorderBrushPointerOver` | PointerOver | **HighlightText** | `A:3812` | SystemControlHighlightAltTransparentRevealBorderBrush |
| `TreeViewItemBorderBrushPressed` | Pressed | **HighlightText** | `A:3813` | SystemControlHighlightAltTransparentRevealBorderBrush |
| `TreeViewItemBorderBrushDisabled` | Disabled | `Transparent` | `A:3814` | SystemControlTransparentBrush |
| `TreeViewItemBorderBrushSelected` | Selected | `Transparent` | `A:3815` | SystemControlTransparentBrush |
| `TreeViewItemBorderBrushSelectedPointerOver` | SelectedPointerOver | **ButtonText** | `A:3816` | SystemControlBackgroundTransparentRevealBorderBrush |
| `TreeViewItemBorderBrushSelectedPressed` | SelectedPressed | **ButtonText** | `A:3817` | SystemControlBackgroundTransparentRevealBorderBrush |
| `TreeViewItemBorderBrushSelectedDisabled` | SelectedDisabled | `Transparent` | `A:3818` | SystemControlTransparentBrush |
| `TreeViewItemCheckBoxBackgroundSelected` | Selected | **Window** | `A:3819` | — |
| `TreeViewItemCheckBoxBorderSelected` | Selected | **ButtonText** | `A:3820` | — |
| `TreeViewItemCheckGlyphSelected` | Selected | **WindowText** | `A:3821` | — |
| `TreeViewItemBackground` | Normal | **Window** | `C:TreeView_themeresources.xaml:102` | SystemColorWindowColorBrush |
| `TreeViewItemBackgroundPointerOver` | PointerOver | **Window** | `C:TreeView_themeresources.xaml:103` | SystemColorWindowColorBrush |
| `TreeViewItemBackgroundPressed` | Pressed | **Window** | `C:TreeView_themeresources.xaml:104` | SystemColorWindowColorBrush |
| `TreeViewItemBackgroundDisabled` | Disabled | **Window** | `C:TreeView_themeresources.xaml:105` | SystemColorWindowColorBrush |
| `TreeViewItemBackgroundSelected` | Selected | **Window** | `C:TreeView_themeresources.xaml:106` | SystemColorWindowColorBrush |
| `TreeViewItemBackgroundSelectedPointerOver` | SelectedPointerOver | **ButtonFace** | `C:TreeView_themeresources.xaml:107` | SystemColorButtonFaceColorBrush |
| `TreeViewItemBackgroundSelectedPressed` | SelectedPressed | **ButtonFace** | `C:TreeView_themeresources.xaml:108` | SystemColorButtonFaceColorBrush |
| `TreeViewItemBackgroundSelectedDisabled` | SelectedDisabled | **Window** | `C:TreeView_themeresources.xaml:109` | SystemColorWindowColorBrush |
| `TreeViewItemForeground` | Normal | **ButtonText** | `C:TreeView_themeresources.xaml:111` | SystemColorButtonTextColorBrush |
| `TreeViewItemForegroundPointerOver` | PointerOver | **Highlight** | `C:TreeView_themeresources.xaml:112` | SystemColorHighlightColorBrush |
| `TreeViewItemForegroundPressed` | Pressed | **Highlight** | `C:TreeView_themeresources.xaml:113` | SystemColorHighlightColorBrush |
| `TreeViewItemForegroundDisabled` | Disabled | **GrayText** | `C:TreeView_themeresources.xaml:114` | SystemColorGrayTextColorBrush |
| `TreeViewItemForegroundSelected` | Selected | **Highlight** | `C:TreeView_themeresources.xaml:115` | SystemColorHighlightColorBrush |
| `TreeViewItemForegroundSelectedPointerOver` | SelectedPointerOver | **ButtonText** | `C:TreeView_themeresources.xaml:116` | SystemColorButtonTextColorBrush |
| `TreeViewItemForegroundSelectedPressed` | SelectedPressed | **ButtonText** | `C:TreeView_themeresources.xaml:117` | SystemColorButtonTextColorBrush |
| `TreeViewItemForegroundSelectedDisabled` | SelectedDisabled | **GrayText** | `C:TreeView_themeresources.xaml:118` | SystemColorGrayTextColorBrush |
| `TreeViewItemBorderBrush` | Normal | **Window** | `C:TreeView_themeresources.xaml:120` | SystemColorWindowColorBrush |
| `TreeViewItemBorderBrushPointerOver` | PointerOver | **Highlight** | `C:TreeView_themeresources.xaml:121` | SystemColorHighlightColorBrush |
| `TreeViewItemBorderBrushPressed` | Pressed | **Window** | `C:TreeView_themeresources.xaml:122` | SystemColorWindowColorBrush |
| `TreeViewItemBorderBrushDisabled` | Disabled | **Window** | `C:TreeView_themeresources.xaml:123` | SystemColorWindowColorBrush |
| `TreeViewItemBorderBrushSelected` | Selected | **Highlight** | `C:TreeView_themeresources.xaml:124` | SystemColorHighlightColorBrush |
| `TreeViewItemBorderBrushSelectedPointerOver` | SelectedPointerOver | **ButtonText** | `C:TreeView_themeresources.xaml:125` | SystemColorButtonTextColorBrush |
| `TreeViewItemBorderBrushSelectedPressed` | SelectedPressed | **ButtonFace** | `C:TreeView_themeresources.xaml:126` | SystemColorButtonFaceColorBrush |
| `TreeViewItemBorderBrushSelectedDisabled` | SelectedDisabled | **GrayText** | `C:TreeView_themeresources.xaml:127` | SystemColorGrayTextColorBrush |
| `TreeViewItemMultiSelectBorderBrushSelected` | Selected | **ButtonText** | `C:TreeView_themeresources.xaml:129` | SystemColorButtonTextColorBrush |
| `TreeViewItemCheckBoxBackgroundSelected` | Selected | **Window** | `C:TreeView_themeresources.xaml:130` | SystemColorWindowColorBrush |
| `TreeViewItemCheckBoxBorderSelected` | Selected | **ButtonText** | `C:TreeView_themeresources.xaml:131` | SystemColorButtonTextColorBrush |
| `TreeViewItemCheckGlyphSelected` | Selected | **WindowText** | `C:TreeView_themeresources.xaml:132` | SystemColorWindowTextColorBrush |
| `TreeViewItemSelectionIndicatorForeground` | Normal | **Highlight** | `C:TreeView_themeresources.xaml:133` | SystemColorHighlightColorBrush |
| `TreeViewItemSelectionIndicatorForegroundPointerOver` | PointerOver | **ButtonText** | `C:TreeView_themeresources.xaml:134` | SystemColorButtonTextColorBrush |
| `TreeViewItemSelectionIndicatorForegroundPressed` | Pressed | **ButtonText** | `C:TreeView_themeresources.xaml:135` | SystemColorButtonTextColorBrush |
| `TreeViewItemSelectionIndicatorForegroundDisabled` | Disabled | **GrayText** | `C:TreeView_themeresources.xaml:136` | SystemColorGrayTextColorBrush |

### MetroNavigationView §28

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `NavigationViewDefaultPaneBackground` | Normal | **Window** | `A:3556` | SystemControlChromeMediumLowAcrylicElementMediumBrush |
| `NavigationViewExpandedPaneBackground` | Normal | **Window** | `A:3557` | — |
| `NavigationViewTopPaneBackground` | Normal | **Window** | `A:3559` | SystemControlChromeMediumLowAcrylicElementMediumBrush |
| `NavigationViewItemBackground` | Normal | **ButtonFace** | `A:3560` | SystemControlBackgroundBaseLowBrush |
| `NavigationViewItemBackgroundPointerOver` | PointerOver | **Highlight** | `A:3561` | SystemControlHighlightListLowRevealBackgroundBrush |
| `NavigationViewItemBackgroundPressed` | Pressed | **Highlight** | `A:3562` | SystemControlHighlightListMediumRevealBackgroundBrush |
| `NavigationViewItemBackgroundDisabled` | Disabled | **ButtonFace** | `A:3563` | SystemControlBackgroundBaseLowBrush |
| `NavigationViewItemBackgroundChecked` | Checked | `Transparent` | `A:3564` | SystemControlTransparentRevealBackgroundBrush |
| `NavigationViewItemBackgroundCheckedPointerOver` | CheckedPointerOver | **Highlight** | `A:3565` | SystemControlHighlightListLowRevealBackgroundBrush |
| `NavigationViewItemBackgroundCheckedPressed` | CheckedPressed | **Highlight** | `A:3566` | SystemControlHighlightListMediumRevealBackgroundBrush |
| `NavigationViewItemBackgroundCheckedDisabled` | CheckedDisabled | `Transparent` | `A:3567` | SystemControlTransparentRevealBackgroundBrush |
| `NavigationViewItemBackgroundSelected` | Selected | **Highlight** | `A:3568` | SystemControlHighlightListLowRevealBackgroundBrush |
| `NavigationViewItemBackgroundSelectedPointerOver` | SelectedPointerOver | **Highlight** | `A:3569` | SystemControlHighlightListLowRevealBackgroundBrush |
| `NavigationViewItemBackgroundSelectedPressed` | SelectedPressed | **Highlight** | `A:3570` | SystemControlHighlightListMediumRevealBackgroundBrush |
| `NavigationViewItemBackgroundSelectedDisabled` | SelectedDisabled | `Transparent` | `A:3571` | SystemControlTransparentRevealBackgroundBrush |
| `NavigationViewItemForeground` | Normal | **ButtonText** | `A:3572` | SystemControlForegroundBaseHighBrush |
| `NavigationViewItemForegroundPointerOver` | PointerOver | **HighlightText** | `A:3573` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundPressed` | Pressed | **HighlightText** | `A:3574` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundDisabled` | Disabled | **GrayText** | `A:3575` | SystemControlDisabledBaseMediumLowBrush |
| `NavigationViewItemForegroundChecked` | Checked | **HighlightText** | `A:3576` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundCheckedPointerOver` | CheckedPointerOver | **HighlightText** | `A:3577` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundCheckedPressed` | CheckedPressed | **HighlightText** | `A:3578` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundCheckedDisabled` | CheckedDisabled | **GrayText** | `A:3579` | SystemControlDisabledBaseMediumLowBrush |
| `NavigationViewItemForegroundSelected` | Selected | **HighlightText** | `A:3580` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundSelectedPointerOver` | SelectedPointerOver | **HighlightText** | `A:3581` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundSelectedPressed` | SelectedPressed | **HighlightText** | `A:3582` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundSelectedDisabled` | SelectedDisabled | **GrayText** | `A:3583` | SystemControlDisabledBaseMediumLowBrush |
| `NavigationViewItemBorderBrush` | Normal | **ButtonText** | `A:3584` | SystemControlBackgroundTransparentRevealBorderBrush |
| `NavigationViewItemBorderBrushPointerOver` | PointerOver | **HighlightText** | `A:3585` | SystemControlHighlightAltTransparentRevealBorderBrush |
| `NavigationViewItemBorderBrushPressed` | Pressed | **HighlightText** | `A:3586` | SystemControlHighlightAltTransparentRevealBorderBrush |
| `NavigationViewItemBorderBrushDisabled` | Disabled | `Transparent` | `A:3587` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushChecked` | Checked | **ButtonText** | `A:3588` | SystemControlBackgroundTransparentRevealBorderBrush |
| `NavigationViewItemBorderBrushCheckedPointerOver` | CheckedPointerOver | **HighlightText** | `A:3589` | SystemControlHighlightAltTransparentRevealBorderBrush |
| `NavigationViewItemBorderBrushCheckedPressed` | CheckedPressed | **HighlightText** | `A:3590` | SystemControlHighlightAltTransparentRevealBorderBrush |
| `NavigationViewItemBorderBrushCheckedDisabled` | CheckedDisabled | `Transparent` | `A:3591` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushSelected` | Selected | **ButtonText** | `A:3592` | SystemControlBackgroundTransparentRevealBorderBrush |
| `NavigationViewItemBorderBrushSelectedPointerOver` | SelectedPointerOver | **HighlightText** | `A:3593` | SystemControlHighlightAltTransparentRevealBorderBrush |
| `NavigationViewItemBorderBrushSelectedPressed` | SelectedPressed | **HighlightText** | `A:3594` | SystemControlHighlightAltTransparentRevealBorderBrush |
| `NavigationViewItemBorderBrushSelectedDisabled` | SelectedDisabled | `Transparent` | `A:3595` | SystemControlTransparentBrush |
| `NavigationViewSelectionIndicatorForeground` | Normal | **HighlightText** | `A:3596` | — |
| `NavigationViewBackButtonBackground` | Normal | **ButtonFace** | `A:3608` | SystemControlBackgroundBaseLowBrush |
| `NavigationViewDefaultPaneBackground` | Normal | **Window** | `C:NavigationView_rs1_themeresources.xaml:166` | — |
| `NavigationViewExpandedPaneBackground` | Normal | **Window** | `C:NavigationView_rs1_themeresources.xaml:167` | — |
| `NavigationViewTopPaneBackground` | Normal | **Window** | `C:NavigationView_rs1_themeresources.xaml:168` | — |
| `NavigationViewContentBackground` | Normal | **Window** | `C:NavigationView_rs1_themeresources.xaml:169` | — |
| `NavigationViewItemBackground` | Normal | **ButtonFace** | `C:NavigationView_rs1_themeresources.xaml:171` | SystemControlBackgroundBaseLowBrush |
| `NavigationViewItemBackgroundPointerOver` | PointerOver | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:172` | SystemControlHighlightListLowBrush |
| `NavigationViewItemBackgroundPressed` | Pressed | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:173` | SystemControlHighlightListMediumBrush |
| `NavigationViewItemBackgroundDisabled` | Disabled | **ButtonFace** | `C:NavigationView_rs1_themeresources.xaml:174` | SystemControlBackgroundBaseLowBrush |
| `NavigationViewItemBackgroundChecked` | Checked | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:175` | SystemControlTransparentBrush |
| `NavigationViewItemBackgroundCheckedPointerOver` | CheckedPointerOver | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:176` | SystemControlHighlightListLowBrush |
| `NavigationViewItemBackgroundCheckedPressed` | CheckedPressed | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:177` | SystemControlHighlightListMediumBrush |
| `NavigationViewItemBackgroundCheckedDisabled` | CheckedDisabled | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:178` | SystemControlTransparentBrush |
| `NavigationViewItemBackgroundSelected` | Selected | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:179` | SystemControlHighlightListLowBrush |
| `NavigationViewItemBackgroundSelectedPointerOver` | SelectedPointerOver | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:180` | SystemControlHighlightListLowBrush |
| `NavigationViewItemBackgroundSelectedPressed` | SelectedPressed | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:181` | SystemControlHighlightListMediumBrush |
| `NavigationViewItemBackgroundSelectedDisabled` | SelectedDisabled | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:182` | SystemControlTransparentBrush |
| `NavigationViewItemForeground` | Normal | **ButtonText** | `C:NavigationView_rs1_themeresources.xaml:184` | SystemControlForegroundBaseHighBrush |
| `NavigationViewItemForegroundPointerOver` | PointerOver | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:185` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundPressed` | Pressed | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:186` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundDisabled` | Disabled | **GrayText** | `C:NavigationView_rs1_themeresources.xaml:187` | SystemControlDisabledBaseMediumLowBrush |
| `NavigationViewItemForegroundChecked` | Checked | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:188` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundCheckedPointerOver` | CheckedPointerOver | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:189` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundCheckedPressed` | CheckedPressed | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:190` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundCheckedDisabled` | CheckedDisabled | **GrayText** | `C:NavigationView_rs1_themeresources.xaml:191` | SystemControlDisabledBaseMediumLowBrush |
| `NavigationViewItemForegroundSelected` | Selected | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:192` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundSelectedPointerOver` | SelectedPointerOver | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:193` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundSelectedPressed` | SelectedPressed | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:194` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewItemForegroundSelectedDisabled` | SelectedDisabled | **GrayText** | `C:NavigationView_rs1_themeresources.xaml:195` | SystemControlDisabledBaseMediumLowBrush |
| `NavigationViewItemBorderBrush` | Normal | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:197` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushPointerOver` | PointerOver | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:198` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushPressed` | Pressed | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:199` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushDisabled` | Disabled | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:200` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushChecked` | Checked | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:201` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushCheckedPointerOver` | CheckedPointerOver | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:202` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushCheckedPressed` | CheckedPressed | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:203` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushCheckedDisabled` | CheckedDisabled | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:204` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushSelected` | Selected | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:205` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushSelectedPointerOver` | SelectedPointerOver | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:206` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushSelectedPressed` | SelectedPressed | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:207` | SystemControlTransparentBrush |
| `NavigationViewItemBorderBrushSelectedDisabled` | SelectedDisabled | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:208` | SystemControlTransparentBrush |
| `NavigationViewItemSeparatorForeground` | Normal | **ButtonText** | `C:NavigationView_rs1_themeresources.xaml:210` | SystemControlForegroundBaseLowBrush |
| `NavigationViewItemHeaderForeground` | Normal | **ButtonText** | `C:NavigationView_rs1_themeresources.xaml:211` | SystemControlForegroundBaseHighBrush |
| `NavigationViewSelectionIndicatorForeground` | Normal | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:213` | — |
| `NavigationViewContentGridBorderBrush` | Normal | `Transparent` | `C:NavigationView_rs1_themeresources.xaml:215` | SystemControlTransparentBrush |
| `TopNavigationViewItemForeground` | Normal | **ButtonText** | `C:NavigationView_rs1_themeresources.xaml:217` | NavigationViewItemForeground → SystemControlForegroundBaseHighBrush |
| `TopNavigationViewItemForegroundPointerOver` | PointerOver | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:218` | SystemControlHighlightAltBaseHighBrush |
| `TopNavigationViewItemForegroundPressed` | Pressed | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:219` | SystemControlHighlightAltBaseHighBrush |
| `TopNavigationViewItemForegroundDisabled` | Disabled | **GrayText** | `C:NavigationView_rs1_themeresources.xaml:220` | SystemControlDisabledBaseMediumLowBrush |
| `TopNavigationViewItemForegroundSelected` | Selected | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:221` | SystemControlHighlightAltBaseHighBrush |
| `TopNavigationViewItemForegroundSelectedPointerOver` | SelectedPointerOver | **ButtonText** | `C:NavigationView_rs1_themeresources.xaml:222` | NavigationViewItemForeground → SystemControlForegroundBaseHighBrush |
| `TopNavigationViewItemForegroundSelectedPressed` | SelectedPressed | **ButtonText** | `C:NavigationView_rs1_themeresources.xaml:223` | NavigationViewItemForeground → SystemControlForegroundBaseHighBrush |
| `TopNavigationViewItemBackgroundPointerOver` | PointerOver | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:224` | SystemControlHighlightAccentBrush |
| `TopNavigationViewItemBackgroundPressed` | Pressed | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:225` | SystemControlHighlightAccentBrush |
| `TopNavigationViewItemBackgroundSelected` | Selected | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:226` | SystemControlHighlightAccentBrush |
| `TopNavigationViewItemBackgroundSelectedPointerOver` | SelectedPointerOver | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:227` | SystemControlHighlightAccentBrush |
| `TopNavigationViewItemBackgroundSelectedPressed` | SelectedPressed | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:228` | SystemControlHighlightAccentBrush |
| `TopNavigationViewItemSeparatorForeground` | Normal | **ButtonText** | `C:NavigationView_rs1_themeresources.xaml:230` | SystemControlForegroundBaseLowBrush |
| `NavigationViewButtonBackgroundPointerOver` | PointerOver | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:232` | SystemControlHighlightListLowBrush |
| `NavigationViewButtonBackgroundPressed` | Pressed | **Highlight** | `C:NavigationView_rs1_themeresources.xaml:233` | SystemControlHighlightListMediumBrush |
| `NavigationViewButtonBackgroundDisabled` | Disabled | **ButtonFace** | `C:NavigationView_rs1_themeresources.xaml:234` | SystemControlBackgroundBaseLowBrush |
| `NavigationViewButtonForegroundPointerOver` | PointerOver | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:235` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewButtonForegroundPressed` | Pressed | **HighlightText** | `C:NavigationView_rs1_themeresources.xaml:236` | SystemControlHighlightAltBaseHighBrush |
| `NavigationViewButtonForegroundDisabled` | Disabled | **GrayText** | `C:NavigationView_rs1_themeresources.xaml:237` | SystemControlDisabledBaseMediumLowBrush |

### MetroColorPicker §29

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ColorPickerSliderThumbBackground` | Normal | **ButtonText** | `A:3609` | SystemControlForegroundBaseHighBrush |
| `ColorPickerSliderThumbBackgroundPointerOver` | PointerOver | **Highlight** | `A:3610` | SystemControlHighlightChromeAltLowBrush |
| `ColorPickerSliderThumbBackgroundPressed` | Pressed | **ButtonText** | `A:3611` | SystemControlForegroundChromeHighBrush |
| `ColorPickerSliderThumbBackgroundDisabled` | Disabled | **GrayText** | `A:3612` | SystemControlDisabledChromeDisabledHighBrush |
| `ColorPickerSliderTrackFillDisabled` | Disabled | **GrayText** | `A:3613` | SystemControlDisabledBaseLowBrush |
| `ColorPickerSliderThumbBackground` | Normal | **ButtonText** | `C:ColorPicker_themeresources.xaml:26` | SystemControlForegroundBaseHighBrush |
| `ColorPickerSliderThumbBackgroundPointerOver` | PointerOver | **Highlight** | `C:ColorPicker_themeresources.xaml:27` | SystemControlHighlightChromeAltLowBrush |
| `ColorPickerSliderThumbBackgroundPressed` | Pressed | **ButtonText** | `C:ColorPicker_themeresources.xaml:28` | SystemControlForegroundBaseHighBrush |
| `ColorPickerSliderThumbBackgroundDisabled` | Disabled | **GrayText** | `C:ColorPicker_themeresources.xaml:29` | SystemControlDisabledChromeDisabledHighBrush |
| `ColorPickerSliderTrackFillDisabled` | Disabled | **GrayText** | `C:ColorPicker_themeresources.xaml:30` | SystemControlDisabledBaseLowBrush |
| `ColorPickerHeaderContentDisabled` | Disabled | **GrayText** | `C:ColorPicker_themeresources.xaml:31` | SystemControlDisabledBaseMediumLowBrush |
| `ColorPickerBorderBrush` | Normal | **ButtonText** | `C:ColorPicker_themeresources.xaml:32` | SystemControlForegroundListLowBrush |

### MetroSwipeControl §32

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `SwipeItemBackground` | Normal | **ButtonFace** | `A:3823` | SystemControlBackgroundBaseLowBrush |
| `SwipeItemForeground` | Normal | **ButtonText** | `A:3824` | SystemControlForegroundBaseHighBrush |
| `SwipeItemBackgroundPressed` | Pressed | **ButtonFace** | `A:3825` | SystemControlBackgroundBaseMediumLowBrush |
| `SwipeItemPreThresholdExecuteForeground` | Normal | **ButtonFace** | `A:3826` | SystemControlBackgroundBaseMediumBrush |
| `SwipeItemPreThresholdExecuteBackground` | Normal | **ButtonFace** | `A:3827` | SystemControlBackgroundBaseLowBrush |
| `SwipeItemPostThresholdExecuteForeground` | Normal | **ButtonText** | `A:3828` | SystemControlForegroundChromeWhiteBrush |
| `SwipeItemPostThresholdExecuteBackground` | Normal | **ButtonFace** | `A:3829` | SystemControlBackgroundAccentBrush |
| `SwipeItemBackground` | Normal | **ButtonFace** | `C:SwipeControl_themeresources.xaml:38` | SystemControlBackgroundBaseLowBrush |
| `SwipeItemForeground` | Normal | **ButtonText** | `C:SwipeControl_themeresources.xaml:39` | SystemControlForegroundBaseHighBrush |
| `SwipeItemBackgroundPressed` | Pressed | **ButtonFace** | `C:SwipeControl_themeresources.xaml:40` | SystemControlBackgroundBaseMediumLowBrush |
| `SwipeItemPreThresholdExecuteForeground` | Normal | **ButtonFace** | `C:SwipeControl_themeresources.xaml:43` | SystemControlBackgroundBaseMediumBrush |
| `SwipeItemPreThresholdExecuteBackground` | Normal | **ButtonFace** | `C:SwipeControl_themeresources.xaml:44` | SystemControlBackgroundBaseLowBrush |
| `SwipeItemPostThresholdExecuteForeground` | Normal | **ButtonText** | `C:SwipeControl_themeresources.xaml:46` | SystemControlForegroundChromeWhiteBrush |
| `SwipeItemPostThresholdExecuteBackground` | Normal | **ButtonFace** | `C:SwipeControl_themeresources.xaml:47` | SystemControlBackgroundAccentBrush |

### MetroTextBox / TextField §34（TextControl）

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `TextControlForeground` | Normal | **ButtonText** | `A:2604` | SystemControlForegroundBaseHighBrush |
| `TextControlForegroundPointerOver` | PointerOver | **ButtonText** | `A:2605` | SystemControlForegroundBaseHighBrush |
| `TextControlForegroundFocused` | Focused | **ButtonText** | `A:2606` | SystemControlForegroundChromeBlackHighBrush |
| `TextControlForegroundDisabled` | Disabled | **GrayText** | `A:2607` | SystemControlDisabledChromeDisabledLowBrush |
| `TextControlBackground` | Normal | **ButtonFace** | `A:2608` | SystemControlBackgroundAltMediumLowBrush |
| `TextControlBackgroundPointerOver` | PointerOver | **ButtonFace** | `A:2609` | SystemControlBackgroundAltMediumBrush |
| `TextControlBackgroundFocused` | Focused | **ButtonFace** | `A:2610` | SystemControlBackgroundChromeWhiteBrush |
| `TextControlBackgroundDisabled` | Disabled | **ButtonFace** | `A:2611` | SystemControlBackgroundBaseLowBrush |
| `TextControlBorderBrush` | Normal | **ButtonText** | `A:2612` | SystemControlForegroundBaseMediumLowBrush |
| `TextControlBorderBrushPointerOver` | PointerOver | **Highlight** | `A:2613` | SystemControlHighlightBaseMediumBrush |
| `TextControlBorderBrushFocused` | Focused | **Highlight** | `A:2614` | SystemControlHighlightAccentBrush |
| `TextControlBorderBrushDisabled` | Disabled | **GrayText** | `A:2615` | SystemControlDisabledBaseLowBrush |
| `TextControlPlaceholderForeground` | Normal | **WindowText** | `A:2616` | SystemControlPageTextBaseMediumBrush |
| `TextControlPlaceholderForegroundPointerOver` | PointerOver | **WindowText** | `A:2617` | SystemControlPageTextBaseMediumBrush |
| `TextControlPlaceholderForegroundFocused` | Focused | **WindowText** | `A:2618` | SystemControlPageTextChromeBlackMediumLowBrush |
| `TextControlPlaceholderForegroundDisabled` | Disabled | **GrayText** | `A:2619` | SystemControlDisabledChromeDisabledLowBrush |
| `TextControlHeaderForeground` | Normal | **ButtonText** | `A:2620` | SystemControlForegroundBaseHighBrush |
| `TextControlHeaderForegroundDisabled` | Disabled | **GrayText** | `A:2621` | SystemControlDisabledBaseMediumLowBrush |
| `TextControlSelectionHighlightColor` | Normal | **Highlight** | `A:2622` | SystemControlHighlightAccentBrush |
| `TextControlButtonBackground` | Normal | `Transparent` | `A:2623` | SystemControlTransparentBrush |
| `TextControlButtonBackgroundPointerOver` | PointerOver | `Transparent` | `A:2624` | SystemControlTransparentBrush |
| `TextControlButtonBackgroundPressed` | Pressed | **Highlight** | `A:2625` | SystemControlHighlightAccentBrush |
| `TextControlButtonBorderBrush` | Normal | `Transparent` | `A:2626` | SystemControlTransparentBrush |
| `TextControlButtonBorderBrushPointerOver` | PointerOver | `Transparent` | `A:2627` | SystemControlTransparentBrush |
| `TextControlButtonBorderBrushPressed` | Pressed | `Transparent` | `A:2628` | SystemControlTransparentBrush |
| `TextControlButtonForeground` | Normal | **ButtonText** | `A:2629` | SystemControlForegroundChromeBlackMediumBrush |
| `TextControlButtonForegroundPointerOver` | PointerOver | **Highlight** | `A:2630` | SystemControlHighlightAccentBrush |
| `TextControlButtonForegroundPressed` | Pressed | **HighlightText** | `A:2631` | SystemControlHighlightAltChromeWhiteBrush |
| `TextControlHighlighterForeground` | Normal | **HighlightText** | `A:2634` | SystemControlHighlightAltBaseHighBrush |
| `TextControlHighlighterBackground` | Normal | **Hotlight** | `A:2635` | SystemControlHyperlinkTextBrush |

### MetroPasswordBox §35

未在一手源 HighContrast 段中。


### MetroCheckBox §36

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `CheckBoxForegroundUnchecked` | Unchecked | **ButtonText** | `A:2159` | SystemControlForegroundBaseHighBrush |
| `CheckBoxForegroundUncheckedPointerOver` | UncheckedPointerOver | **ButtonText** | `A:2160` | SystemControlForegroundBaseHighBrush |
| `CheckBoxForegroundUncheckedPressed` | UncheckedPressed | **ButtonText** | `A:2161` | SystemControlForegroundBaseHighBrush |
| `CheckBoxForegroundUncheckedDisabled` | UncheckedDisabled | **GrayText** | `A:2162` | SystemControlDisabledBaseMediumLowBrush |
| `CheckBoxForegroundChecked` | Checked | **ButtonText** | `A:2163` | SystemControlForegroundBaseHighBrush |
| `CheckBoxForegroundCheckedPointerOver` | CheckedPointerOver | **ButtonText** | `A:2164` | SystemControlForegroundBaseHighBrush |
| `CheckBoxForegroundCheckedPressed` | CheckedPressed | **ButtonText** | `A:2165` | SystemControlForegroundBaseHighBrush |
| `CheckBoxForegroundCheckedDisabled` | CheckedDisabled | **GrayText** | `A:2166` | SystemControlDisabledBaseMediumLowBrush |
| `CheckBoxForegroundIndeterminate` | Indeterminate | **ButtonText** | `A:2167` | SystemControlForegroundBaseHighBrush |
| `CheckBoxForegroundIndeterminatePointerOver` | IndeterminatePointerOver | **ButtonText** | `A:2168` | SystemControlForegroundBaseHighBrush |
| `CheckBoxForegroundIndeterminatePressed` | IndeterminatePressed | **ButtonText** | `A:2169` | SystemControlForegroundBaseHighBrush |
| `CheckBoxForegroundIndeterminateDisabled` | IndeterminateDisabled | **GrayText** | `A:2170` | SystemControlDisabledBaseMediumLowBrush |
| `CheckBoxBackgroundUnchecked` | Unchecked | `Transparent` | `A:2171` | SystemControlTransparentBrush |
| `CheckBoxBackgroundUncheckedPointerOver` | UncheckedPointerOver | `Transparent` | `A:2172` | SystemControlTransparentBrush |
| `CheckBoxBackgroundUncheckedPressed` | UncheckedPressed | `Transparent` | `A:2173` | SystemControlTransparentBrush |
| `CheckBoxBackgroundUncheckedDisabled` | UncheckedDisabled | `Transparent` | `A:2174` | SystemControlTransparentBrush |
| `CheckBoxBackgroundChecked` | Checked | `Transparent` | `A:2175` | SystemControlTransparentBrush |
| `CheckBoxBackgroundCheckedPointerOver` | CheckedPointerOver | `Transparent` | `A:2176` | SystemControlTransparentBrush |
| `CheckBoxBackgroundCheckedPressed` | CheckedPressed | `Transparent` | `A:2177` | SystemControlTransparentBrush |
| `CheckBoxBackgroundCheckedDisabled` | CheckedDisabled | `Transparent` | `A:2178` | SystemControlTransparentBrush |
| `CheckBoxBackgroundIndeterminate` | Indeterminate | `Transparent` | `A:2179` | SystemControlTransparentBrush |
| `CheckBoxBackgroundIndeterminatePointerOver` | IndeterminatePointerOver | `Transparent` | `A:2180` | SystemControlTransparentBrush |
| `CheckBoxBackgroundIndeterminatePressed` | IndeterminatePressed | `Transparent` | `A:2181` | SystemControlTransparentBrush |
| `CheckBoxBackgroundIndeterminateDisabled` | IndeterminateDisabled | `Transparent` | `A:2182` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushUnchecked` | Unchecked | `Transparent` | `A:2183` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushUncheckedPointerOver` | UncheckedPointerOver | `Transparent` | `A:2184` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushUncheckedPressed` | UncheckedPressed | `Transparent` | `A:2185` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushUncheckedDisabled` | UncheckedDisabled | `Transparent` | `A:2186` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushChecked` | Checked | `Transparent` | `A:2187` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushCheckedPointerOver` | CheckedPointerOver | `Transparent` | `A:2188` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushCheckedPressed` | CheckedPressed | `Transparent` | `A:2189` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushCheckedDisabled` | CheckedDisabled | `Transparent` | `A:2190` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushIndeterminate` | Indeterminate | `Transparent` | `A:2191` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushIndeterminatePointerOver` | IndeterminatePointerOver | `Transparent` | `A:2192` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushIndeterminatePressed` | IndeterminatePressed | `Transparent` | `A:2193` | SystemControlTransparentBrush |
| `CheckBoxBorderBrushIndeterminateDisabled` | IndeterminateDisabled | `Transparent` | `A:2194` | SystemControlTransparentBrush |
| `CheckBoxCheckBackgroundStrokeUnchecked` | Unchecked | **ButtonText** | `A:2195` | SystemControlForegroundBaseMediumHighBrush |
| `CheckBoxCheckBackgroundStrokeUncheckedPointerOver` | UncheckedPointerOver | **Highlight** | `A:2196` | SystemControlHighlightBaseHighBrush |
| `CheckBoxCheckBackgroundStrokeUncheckedPressed` | UncheckedPressed | **Highlight** | `A:2197` | SystemControlHighlightTransparentBrush |
| `CheckBoxCheckBackgroundStrokeUncheckedDisabled` | UncheckedDisabled | **GrayText** | `A:2198` | SystemControlDisabledBaseMediumLowBrush |
| `CheckBoxCheckBackgroundStrokeChecked` | Checked | **Highlight** | `A:2199` | SystemControlHighlightTransparentBrush |
| `CheckBoxCheckBackgroundStrokeCheckedPointerOver` | CheckedPointerOver | **Highlight** | `A:2200` | SystemControlHighlightBaseHighBrush |
| `CheckBoxCheckBackgroundStrokeCheckedPressed` | CheckedPressed | **Highlight** | `A:2201` | SystemControlHighlightTransparentBrush |
| `CheckBoxCheckBackgroundStrokeCheckedDisabled` | CheckedDisabled | **GrayText** | `A:2202` | SystemControlDisabledBaseMediumLowBrush |
| `CheckBoxCheckBackgroundStrokeIndeterminate` | Indeterminate | **ButtonText** | `A:2203` | SystemControlForegroundAccentBrush |
| `CheckBoxCheckBackgroundStrokeIndeterminatePointerOver` | IndeterminatePointerOver | **Highlight** | `A:2204` | SystemControlHighlightAccentBrush |
| `CheckBoxCheckBackgroundStrokeIndeterminatePressed` | IndeterminatePressed | **Highlight** | `A:2205` | SystemControlHighlightBaseMediumBrush |
| `CheckBoxCheckBackgroundStrokeIndeterminateDisabled` | IndeterminateDisabled | **GrayText** | `A:2206` | SystemControlDisabledBaseMediumLowBrush |
| `CheckBoxCheckBackgroundFillUnchecked` | Unchecked | `Transparent` | `A:2207` | SystemControlTransparentBrush |
| `CheckBoxCheckBackgroundFillUncheckedPointerOver` | UncheckedPointerOver | `Transparent` | `A:2208` | SystemControlTransparentBrush |
| `CheckBoxCheckBackgroundFillUncheckedPressed` | UncheckedPressed | **ButtonFace** | `A:2209` | SystemControlBackgroundBaseMediumBrush |
| `CheckBoxCheckBackgroundFillUncheckedDisabled` | UncheckedDisabled | `Transparent` | `A:2210` | SystemControlTransparentBrush |
| `CheckBoxCheckBackgroundFillChecked` | Checked | **Highlight** | `A:2211` | SystemControlHighlightAccentBrush |
| `CheckBoxCheckBackgroundFillCheckedPointerOver` | CheckedPointerOver | **ButtonFace** | `A:2212` | SystemControlBackgroundAccentBrush |
| `CheckBoxCheckBackgroundFillCheckedPressed` | CheckedPressed | **Highlight** | `A:2213` | SystemControlHighlightBaseMediumBrush |
| `CheckBoxCheckBackgroundFillCheckedDisabled` | CheckedDisabled | `Transparent` | `A:2214` | SystemControlTransparentBrush |
| `CheckBoxCheckBackgroundFillIndeterminate` | Indeterminate | **Highlight** | `A:2215` | SystemControlHighlightTransparentBrush |
| `CheckBoxCheckBackgroundFillIndeterminatePointerOver` | IndeterminatePointerOver | **Highlight** | `A:2216` | SystemControlHighlightTransparentBrush |
| `CheckBoxCheckBackgroundFillIndeterminatePressed` | IndeterminatePressed | **Highlight** | `A:2217` | SystemControlHighlightTransparentBrush |
| `CheckBoxCheckBackgroundFillIndeterminateDisabled` | IndeterminateDisabled | `Transparent` | `A:2218` | SystemControlTransparentBrush |
| `CheckBoxCheckGlyphForegroundUnchecked` | Unchecked | **HighlightText** | `A:2219` | SystemControlHighlightAltChromeWhiteBrush |
| `CheckBoxCheckGlyphForegroundUncheckedPointerOver` | UncheckedPointerOver | **HighlightText** | `A:2220` | SystemControlHighlightAltChromeWhiteBrush |
| `CheckBoxCheckGlyphForegroundUncheckedPressed` | UncheckedPressed | **HighlightText** | `A:2221` | SystemControlHighlightAltChromeWhiteBrush |
| `CheckBoxCheckGlyphForegroundUncheckedDisabled` | UncheckedDisabled | **HighlightText** | `A:2222` | SystemControlHighlightAltChromeWhiteBrush |
| `CheckBoxCheckGlyphForegroundChecked` | Checked | **HighlightText** | `A:2223` | SystemControlHighlightAltChromeWhiteBrush |
| `CheckBoxCheckGlyphForegroundCheckedPointerOver` | CheckedPointerOver | **ButtonText** | `A:2224` | SystemControlForegroundChromeWhiteBrush |
| `CheckBoxCheckGlyphForegroundCheckedPressed` | CheckedPressed | **ButtonText** | `A:2225` | SystemControlForegroundChromeWhiteBrush |
| `CheckBoxCheckGlyphForegroundCheckedDisabled` | CheckedDisabled | **GrayText** | `A:2226` | SystemControlDisabledBaseMediumLowBrush |
| `CheckBoxCheckGlyphForegroundIndeterminate` | Indeterminate | **ButtonText** | `A:2227` | SystemControlForegroundBaseMediumHighBrush |
| `CheckBoxCheckGlyphForegroundIndeterminatePointerOver` | IndeterminatePointerOver | **ButtonText** | `A:2228` | SystemControlForegroundBaseHighBrush |
| `CheckBoxCheckGlyphForegroundIndeterminatePressed` | IndeterminatePressed | **ButtonText** | `A:2229` | SystemControlForegroundBaseMediumBrush |
| `CheckBoxCheckGlyphForegroundIndeterminateDisabled` | IndeterminateDisabled | **GrayText** | `A:2230` | SystemControlDisabledBaseMediumLowBrush |

### MetroNumberBox §37

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `NumberBoxPopupIndicatorForeground` | Normal | **ButtonText** | `C:NumberBox_themeresources.xaml:40` | SystemControlForegroundBaseMediumBrush |
| `NumberBoxPopupSpinButtonBackground` | Normal | `Transparent` | `C:NumberBox_themeresources.xaml:50` | SystemControlTransparentBrush |

### MetroAutoSuggestBox §38

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `AutoSuggestBoxSuggestionsListBackground` | Normal | **ButtonFace** | `A:3792` | SystemControlBackgroundChromeMediumLowBrush |
| `AutoSuggestBoxSuggestionsListBorderBrush` | Normal | **ButtonText** | `A:3793` | SystemControlTransientBorderBrush → SystemControlForegroundChromeHighBrush |
| `AutoSuggestBoxLightDismissOverlayBackground` | Normal | **Window**（Opacity 0.6） | `A:3794` | SystemControlPageBackgroundMediumAltMediumBrush |
| `AutoSuggestBoxSuggestionsListBackground` | Normal | **ButtonFace** | `C:AutoSuggestBox_themeresources.xaml:20` | SystemControlBackgroundChromeMediumLowBrush |
| `AutoSuggestBoxLightDismissOverlayBackground` | Normal | **Window**（Opacity 0.6） | `C:AutoSuggestBox_themeresources.xaml:23` | SystemControlPageBackgroundMediumAltMediumBrush |

### MetroDropdownMenu §39（RadioMenuFlyoutItem）

未在一手源 HighContrast 段中。


### MetroCommandBarFlyout §40

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `CommandBarFlyoutButtonBackground` | Normal | **ButtonFace** | `A:3858` | — |
| `CommandBarFlyoutBackground` | Normal | **ButtonFace** | `C:CommandBarFlyout_themeresources.xaml:91` | SystemControlBackgroundBaseLowBrush |
| `CommandBarFlyoutForeground` | Normal | **ButtonText** | `C:CommandBarFlyout_themeresources.xaml:92` | SystemControlForegroundBaseHighBrush |
| `CommandBarFlyoutBorderBrush` | Normal | **ButtonText** | `C:CommandBarFlyout_themeresources.xaml:93` | SystemControlForegroundTransparentBrush |
| `CommandBarFlyoutAppBarButtonBackground` | Normal | **Highlight**（Opacity 0） | `C:CommandBarFlyout_themeresources.xaml:94` | — |
| `CommandBarFlyoutAppBarButtonBackgroundPointerOver` | PointerOver | **Highlight** | `C:CommandBarFlyout_themeresources.xaml:95` | SystemControlHighlightListLowBrush |
| `CommandBarFlyoutAppBarButtonBackgroundPressed` | Pressed | **Highlight** | `C:CommandBarFlyout_themeresources.xaml:96` | SystemControlHighlightListMediumBrush |
| `CommandBarFlyoutAppBarButtonBackgroundDisabled` | Disabled | **ButtonFace** | `C:CommandBarFlyout_themeresources.xaml:97` | SystemControlBackgroundBaseLowBrush |
| `CommandBarFlyoutAppBarButtonForeground` | Normal | **ButtonText** | `C:CommandBarFlyout_themeresources.xaml:98` | SystemControlForegroundBaseHighBrush |
| `CommandBarFlyoutAppBarButtonForegroundPointerOver` | PointerOver | **HighlightText** | `C:CommandBarFlyout_themeresources.xaml:99` | SystemControlHighlightAltBaseHighBrush |
| `CommandBarFlyoutAppBarButtonForegroundPressed` | Pressed | **HighlightText** | `C:CommandBarFlyout_themeresources.xaml:100` | SystemControlHighlightAltBaseHighBrush |
| `CommandBarFlyoutAppBarButtonForegroundDisabled` | Disabled | **GrayText** | `C:CommandBarFlyout_themeresources.xaml:101` | SystemControlDisabledBaseMediumLowBrush |
| `CommandBarFlyoutAppBarButtonKeyboardTextLabelForeground` | Normal | **ButtonText** | `C:CommandBarFlyout_themeresources.xaml:102` | SystemControlForegroundBaseHighBrush |
| `CommandBarFlyoutAppBarButtonKeyboardTextLabelForegroundPointerOver` | PointerOver | **HighlightText** | `C:CommandBarFlyout_themeresources.xaml:103` | SystemControlHighlightAltBaseHighBrush |
| `CommandBarFlyoutAppBarButtonKeyboardTextLabelForegroundPressed` | Pressed | **HighlightText** | `C:CommandBarFlyout_themeresources.xaml:104` | SystemControlHighlightAltBaseHighBrush |
| `CommandBarFlyoutAppBarButtonSubItemChevronForeground` | Normal | **ButtonText** | `C:CommandBarFlyout_themeresources.xaml:105` | SystemControlForegroundBaseHighBrush |
| `CommandBarFlyoutAppBarButtonSubItemChevronPointerOverForeground` | PointerOver | **HighlightText** | `C:CommandBarFlyout_themeresources.xaml:106` | SystemControlHighlightAltBaseHighBrush |
| `CommandBarFlyoutAppBarButtonSubItemChevronPressedForeground` | Pressed | **HighlightText** | `C:CommandBarFlyout_themeresources.xaml:107` | SystemControlHighlightAltBaseHighBrush |
| `CommandBarFlyoutAppBarButtonSubItemChevronSubMenuOpenedForeground` | SubMenuOpened | **HighlightText** | `C:CommandBarFlyout_themeresources.xaml:108` | SystemControlHighlightAltBaseHighBrush |
| `CommandBarFlyoutAppBarButtonSubItemChevronDisabledForeground` | Disabled | **GrayText** | `C:CommandBarFlyout_themeresources.xaml:109` | SystemControlDisabledBaseMediumLowBrush |
| `CommandBarFlyoutAppBarButtonBackgroundChecked` | Checked | **Highlight** | `C:CommandBarFlyout_themeresources.xaml:110` | SystemControlHighlightAccentBrush |
| `CommandBarFlyoutAppBarButtonBackgroundCheckedPointerOver` | CheckedPointerOver | **Highlight** | `C:CommandBarFlyout_themeresources.xaml:111` | SystemControlHighlightAccentBrush |
| `CommandBarFlyoutAppBarButtonBackgroundCheckedPressed` | CheckedPressed | **Highlight** | `C:CommandBarFlyout_themeresources.xaml:112` | SystemControlHighlightBaseMediumLowBrush |
| `CommandBarFlyoutAppBarButtonBackgroundCheckedDisabled` | CheckedDisabled | **ButtonFace** | `C:CommandBarFlyout_themeresources.xaml:113` | SystemControlBackgroundBaseLowBrush |
| `CommandBarFlyoutAppBarButtonForegroundChecked` | Checked | **HighlightText** | `C:CommandBarFlyout_themeresources.xaml:114` | SystemControlHighlightAltChromeWhiteBrush |
| `CommandBarFlyoutAppBarButtonForegroundCheckedPointerOver` | CheckedPointerOver | **HighlightText** | `C:CommandBarFlyout_themeresources.xaml:115` | SystemControlHighlightAltChromeWhiteBrush |
| `CommandBarFlyoutAppBarButtonForegroundCheckedPressed` | CheckedPressed | **HighlightText** | `C:CommandBarFlyout_themeresources.xaml:116` | SystemControlHighlightAltChromeWhiteBrush |
| `CommandBarFlyoutAppBarButtonForegroundCheckedDisabled` | CheckedDisabled | **GrayText** | `C:CommandBarFlyout_themeresources.xaml:117` | SystemControlDisabledBaseMediumLowBrush |
| `CommandBarFlyoutAppBarButtonBorderBrush` | Normal | **ButtonText** | `C:CommandBarFlyout_themeresources.xaml:118` | SystemControlForegroundTransparentBrush |
| `CommandBarFlyoutButtonBackground` | Normal | **ButtonFace** | `C:CommandBarFlyout_themeresources.xaml:123` | — |

### MetroScrollView §42（ScrollBar）

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ScrollBarBackground` | Normal | `Transparent` | `A:2329` | SystemControlTransparentBrush |
| `ScrollBarBackgroundPointerOver` | PointerOver | `Transparent` | `A:2330` | SystemControlTransparentBrush |
| `ScrollBarBackgroundDisabled` | Disabled | `Transparent` | `A:2331` | SystemControlTransparentBrush |
| `ScrollBarForeground` | Normal | `Transparent` | `A:2332` | SystemControlTransparentBrush |
| `ScrollBarBorderBrush` | Normal | `Transparent` | `A:2333` | SystemControlTransparentBrush |
| `ScrollBarBorderBrushPointerOver` | PointerOver | `Transparent` | `A:2334` | SystemControlTransparentBrush |
| `ScrollBarBorderBrushDisabled` | Disabled | `Transparent` | `A:2335` | SystemControlTransparentBrush |
| `ScrollBarButtonBackground` | Normal | `Transparent` | `A:2336` | SystemControlTransparentBrush |
| `ScrollBarButtonBackgroundPointerOver` | PointerOver | **ButtonFace** | `A:2337` | SystemControlBackgroundListLowBrush |
| `ScrollBarButtonBackgroundPressed` | Pressed | **ButtonFace** | `A:2338` | SystemControlBackgroundBaseMediumBrush |
| `ScrollBarButtonBackgroundDisabled` | Disabled | `Transparent` | `A:2339` | SystemControlTransparentBrush |
| `ScrollBarButtonBorderBrush` | Normal | `Transparent` | `A:2340` | SystemControlTransparentBrush |
| `ScrollBarButtonBorderBrushPointerOver` | PointerOver | `Transparent` | `A:2341` | SystemControlTransparentBrush |
| `ScrollBarButtonBorderBrushPressed` | Pressed | `Transparent` | `A:2342` | SystemControlTransparentBrush |
| `ScrollBarButtonBorderBrushDisabled` | Disabled | `Transparent` | `A:2343` | SystemControlTransparentBrush |
| `ScrollBarButtonArrowForeground` | Normal | **ButtonText** | `A:2344` | SystemControlForegroundBaseHighBrush |
| `ScrollBarButtonArrowForegroundPointerOver` | PointerOver | **HighlightText** | `A:2345` | SystemControlHighlightAltBaseHighBrush |
| `ScrollBarButtonArrowForegroundPressed` | Pressed | **HighlightText** | `A:2346` | SystemControlHighlightAltAltHighBrush |
| `ScrollBarButtonArrowForegroundDisabled` | Disabled | **GrayText** | `A:2347` | SystemControlDisabledBaseHighBrush |
| `ScrollBarThumbFill` | Normal | **ButtonText** | `A:2348` | SystemControlForegroundChromeDisabledLowBrush |
| `ScrollBarThumbFillPointerOver` | PointerOver | **Highlight** | `A:2349` | SystemControlHighlightBaseMediumLowBrush |
| `ScrollBarThumbFillPressed` | Pressed | **Highlight** | `A:2350` | SystemControlHighlightBaseMediumBrush |
| `ScrollBarThumbFillDisabled` | Disabled | **GrayText** | `A:2351` | SystemControlDisabledBaseHighBrush |
| `ScrollBarTrackFill` | Normal | **Window** | `A:2352` | SystemControlPageBackgroundChromeLowBrush |
| `ScrollBarTrackFillPointerOver` | PointerOver | **Window** | `A:2353` | SystemControlPageBackgroundChromeLowBrush |
| `ScrollBarTrackFillDisabled` | Disabled | **GrayText** | `A:2354` | SystemControlDisabledTransparentBrush |
| `ScrollBarTrackStroke` | Normal | **ButtonText** | `A:2355` | SystemControlForegroundTransparentBrush |
| `ScrollBarTrackStrokePointerOver` | PointerOver | **ButtonText** | `A:2356` | SystemControlForegroundTransparentBrush |
| `ScrollBarTrackStrokeDisabled` | Disabled | **GrayText** | `A:2357` | SystemControlDisabledTransparentBrush |
| `ScrollBarPanningThumbBackgroundDisabled` | Disabled | **GrayText** | `A:2358` | SystemControlDisabledChromeHighBrush |
| `ScrollBarThumbBackgroundColor` | Normal | **ButtonText** | `A:2359` | — |
| `ScrollBarPanningThumbBackgroundColor` | Normal | **ButtonText** | `A:2360` | — |
| `ScrollBarThumbBackground` | Normal | **ButtonText** | `A:2361` | ScrollBarThumbBackgroundColor |
| `ScrollBarPanningThumbBackground` | Normal | **ButtonText** | `A:2362` | ScrollBarPanningThumbBackgroundColor |
| `ScrollViewScrollBarsSeparatorBackground` | Normal | `Transparent` | `C:ScrollView_rs1_themeresources.xaml:13` | SystemControlTransparentBrush |

### MetroSlider §43

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `SliderContainerBackground` | Normal | `Transparent` | `A:2090` | SystemControlTransparentBrush |
| `SliderContainerBackgroundPointerOver` | PointerOver | `Transparent` | `A:2091` | SystemControlTransparentBrush |
| `SliderContainerBackgroundPressed` | Pressed | `Transparent` | `A:2092` | SystemControlTransparentBrush |
| `SliderContainerBackgroundDisabled` | Disabled | `Transparent` | `A:2093` | SystemControlTransparentBrush |
| `SliderThumbBackground` | Normal | **ButtonText** | `A:2094` | SystemControlForegroundAccentBrush |
| `SliderThumbBackgroundPointerOver` | PointerOver | **Highlight** | `A:2095` | SystemControlHighlightChromeAltLowBrush |
| `SliderThumbBackgroundPressed` | Pressed | **Highlight** | `A:2096` | SystemControlHighlightChromeHighBrush |
| `SliderThumbBackgroundDisabled` | Disabled | **GrayText** | `A:2097` | SystemControlDisabledChromeDisabledHighBrush |
| `SliderTrackFill` | Normal | **ButtonText** | `A:2098` | SystemControlForegroundBaseMediumLowBrush |
| `SliderTrackFillPointerOver` | PointerOver | **ButtonText** | `A:2099` | SystemControlForegroundBaseMediumBrush |
| `SliderTrackFillPressed` | Pressed | **ButtonText** | `A:2100` | SystemControlForegroundBaseMediumLowBrush |
| `SliderTrackFillDisabled` | Disabled | **GrayText** | `A:2101` | SystemControlDisabledChromeDisabledHighBrush |
| `SliderTrackValueFill` | Normal | **Highlight** | `A:2102` | SystemControlHighlightAccentBrush |
| `SliderTrackValueFillPointerOver` | PointerOver | **Highlight** | `A:2103` | SystemControlHighlightAccentBrush |
| `SliderTrackValueFillPressed` | Pressed | **Highlight** | `A:2104` | SystemControlHighlightAccentBrush |
| `SliderTrackValueFillDisabled` | Disabled | **GrayText** | `A:2105` | SystemControlDisabledChromeDisabledHighBrush |
| `SliderHeaderForeground` | Normal | **ButtonText** | `A:2106` | SystemControlForegroundBaseHighBrush |
| `SliderHeaderForegroundDisabled` | Disabled | **GrayText** | `A:2107` | SystemControlDisabledBaseMediumLowBrush |
| `SliderTickBarFill` | Normal | **ButtonText** | `A:2108` | SystemControlForegroundBaseMediumLowBrush |
| `SliderTickBarFillDisabled` | Disabled | **GrayText** | `A:2109` | SystemControlDisabledBaseMediumLowBrush |
| `SliderInlineTickBarFill` | Normal | **ButtonFace** | `A:2110` | SystemControlBackgroundAltHighBrush |

### MetroSplitView

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `SplitViewLightDismissOverlayBackground` | Normal | **Window**（Opacity 0.6） | `A:2723` | SystemControlPageBackgroundMediumAltMediumBrush |
| `SplitViewLightDismissOverlayBackground` | Normal | **Window**（Opacity 0.6） | `C:SplitView_themeresources.xaml:20` | SystemControlPageBackgroundMediumAltMediumBrush |

### ToolTip（框架提示）

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `ToolTipForeground` | Normal | **ButtonText** | `A:2529` | SystemControlForegroundBaseHighBrush |
| `ToolTipBackground` | Normal | **ButtonFace** | `A:2530` | SystemControlBackgroundChromeMediumLowBrush |
| `ToolTipBorderBrush` | Normal | **ButtonText** | `A:2531` | SystemControlTransientBorderBrush → SystemControlForegroundChromeHighBrush |

### 焦点框 / 超链接 / 页面（框架级）

| 键 | 状态 | 高对比终端色 | 出处 | 经由 |
|---|---|---|---|---|
| `SystemControlFocusVisualPrimaryBrush` | Normal | **ButtonText** | `A:2018` | — |
| `SystemControlFocusVisualSecondaryBrush` | Normal | **ButtonFace** | `A:2019` | — |
| `SystemControlHyperlinkTextBrush` | Normal | **Hotlight** | `A:2068` | — |
| `SystemControlHyperlinkBaseHighBrush` | Normal | **Hotlight** | `A:2069` | — |
| `SystemControlHyperlinkBaseMediumBrush` | Normal | **WindowText** | `A:2070` | — |
| `SystemControlHyperlinkBaseMediumHighBrush` | Normal | **Hotlight** | `A:2071` | — |
| `SystemControlPageBackgroundAltMediumBrush` | Normal | **Window** | `A:2072` | — |
| `SystemControlPageBackgroundAltHighBrush` | Normal | **Window** | `A:2073` | — |
| `SystemControlPageTextBaseHighBrush` | Normal | **WindowText** | `A:2081` | — |
| `SystemControlPageTextBaseMediumBrush` | Normal | **WindowText** | `A:2082` | — |
| `SystemControlPageTextChromeBlackMediumLowBrush` | Normal | **WindowText** | `A:2083` | — |

### 无 UWP 对应或无笔刷

- MetroTwoPaneView §22（纯布局，无笔刷）：未在一手源中。
- MetroParallaxView §30（纯位移，无笔刷）：未在一手源中。
- MetroAnimatedIcon §31：未在一手源中。
- MetroGrid §33（纯布局）：未在一手源中。
- MetroRepeater §41（无模板笔刷）：未在一手源中。
- MetroStatusBar：未在一手源中。
- MetroTextEditor：未在一手源中。
- MetroSelectableText：未在一手源中。
- MetroRichTextBlock：未在一手源中。
