# 亚克力（Win10 配方）· 交付

上位：用户 2026-12-05「我需要真的亚克力效果，参考 win10 的做法，低成本合成」。
配方正典：`docs/ACRYLIC_RECIPE.md`。分支 `oc/acrylic`。

## 一、为什么旧实现是假的

`gallery_acrylic.rs` 把三块主题色拼成底纹再模糊 + 加噪。它拿不到窗口背后的东西，
只是把「颜色不均匀」伪装成材质；用户看到的色带就是它。

## 二、本次实现

1. `kanesumi-canvas::Acrylic` 补齐 Win10 的缺层：
   - `with_saturation`：模糊后、着色前提饱和（1.1–1.15）；
   - `with_luminosity(target, opacity)`：把亮度拉向主题目标、保色相，暗色在亮壁纸上仍可读；
   - `with_grain`：最终分辨率上做排除混合噪声，确定性哈希、可复现。
   - 默认值保持旧行为（saturation 1 / luminosity 0 / grain 0）。
2. Gallery V2 侧栏（`acrylic_pane.rs`）：
   - 合成器 `ether_backdrop_v1` 可用 → 真实时模糊（壁纸 / 背后内容），应用只叠 2% 颗粒；
   - 不可用 → 客户端烘焙壁纸：1/4 域模糊 + 提饱和 + 亮度层 + 低不透明度 tint + 颗粒；
   - 无壁纸 / 高对比 → `SurfaceVariant` 纯色。
   - 缓存键 = 材质 / 配色 / 参数 / 物理尺寸；不 resize 零重算。
3. `shell.rs`：`initial_backdrop_probe` + `on_layer_event` 能力切换 + `take_layer_commands`
   下发/撤销 `SetBackdrop(Main)`；合成器模式下根部背景透明。

## 三、修掉的缺陷

`grain` 首版把噪声基色写成 `0.5 ± amp`，排除混合会把整幅压成 0.5 灰（对比度归零）。
改为 `[−amp/2, +amp/2]` 后均值保持、对比度不变；`grain_is_deterministic_and_subtle`
增加方差断言防回归。

## 四、验证

```
cargo test -p kanesumi-canvas --lib acrylic       6 passed（含颗粒 / 饱和度）
cargo test -p kanesumi-gallery --lib              68 passed
cargo test --workspace -- --test-threads=1        ok
cargo clippy --workspace --all-targets            0 error
```

截图（离屏，客户端烘焙壁纸 = Win10 `Backdrop` 路径）：
`~/.local/state/kanesumi/dg-1/home-{light,dark}-1x.png`、`button-{light,dark}-1x.png`。

已看图：暗色侧栏压成深色玻璃、白字可读；亮色侧栏是奶白玻璃、保留壁纸色相；颗粒在 1× 下不可见
（不脏），2× 下为细噪点。

## 五、未做 / 边界

- Ether 合成器的实时背板路径（`ether_backdrop_v1`）已接线，但本机是 Plasma/KWin，**未在
  Ether 会话实测**；能力不可用时自动落到客户端烘焙。
- 亮度层是 luma 缩放近似（非 HSL）；噪点是程序化哈希（非微软 noise 资源）。
- 合成器材质协议暂无亮度层 / 噪点字段，颗粒由客户端补。
- 旧默认 Gallery 仍用假亚克力，dg-3 翻缺省后退役。
