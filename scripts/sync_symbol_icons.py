#!/usr/bin/env python3
"""把 ether-theme 已画好的 Symbol 图标同步进 Kanesumi 自带包。

用法：python3 scripts/sync_symbol_icons.py <ether-theme 根>

对 `kanesumi-controls/src/symbol.rs` 里每个 `Symbol` 的 freedesktop 候选名，按表中顺序
在 `<ether-theme>/icons/ether/` 找第一张画稿（`ALIASES` 解析到画稿文件），逐字节复制到
`kanesumi-controls/src/symbol_icons/<候选名>.svg`。同时：

- 按名字排序重写 `BUNDLED` 表（只改表，不碰其它代码）；
- 更新 `symbol.rs` 文件头的 ether-theme 提交号；
- 写 `docs/elegance/symbol_coverage.tsv`（Symbol / 命中的候选名 / ether 或 missing）。

脚本幂等：同一份 ether-theme 连跑两次，`git diff` 为空。不在本仓画或改 SVG。
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SYMBOL_RS = ROOT / "kanesumi-controls" / "src" / "symbol.rs"
BUNDLE_DIR = ROOT / "kanesumi-controls" / "src" / "symbol_icons"
COVERAGE = ROOT / "docs" / "elegance" / "symbol_coverage.tsv"

SYMBOL_ROW = re.compile(
    r'^\s*([A-Za-z_][A-Za-z0-9_]*)\s*=>\s*\(\s*\'\\u\{[0-9A-Fa-f]+\}\'\s*,\s*'
    r'"([^"]+)"\s*,\s*\[(.*?)\]\s*\)\s*,\s*$'
)
NAME_RE = re.compile(r'"([^"]+)"')
COMMIT_LINE = re.compile(r"^// 真源提交：.*$", re.MULTILINE)
TABLE_OPEN = "pub(crate) const BUNDLED: &[(&str, &[u8])] = &[\n"


def fail(message: str) -> None:
    raise SystemExit(f"sync_symbol_icons: {message}")


def read_symbols() -> list[tuple[str, str, list[str]]]:
    text = SYMBOL_RS.read_text(encoding="utf-8")
    block = re.search(r"define_symbols!\s*\{(.*?)\n\}", text, re.S)
    if block is None:
        fail("symbol.rs 里找不到 define_symbols! 块")
    rows: list[tuple[str, str, list[str]]] = []
    for line in block.group(1).splitlines():
        m = SYMBOL_ROW.match(line)
        if m:
            rows.append((m.group(1), m.group(2), NAME_RE.findall(m.group(3))))
    if len(rows) != 197:
        fail(f"解析到 {len(rows)} 个 Symbol，预期 197（表格式变了？）")
    return rows


def read_aliases(theme_root: Path) -> dict[str, str]:
    path = theme_root / "icons" / "ether" / "ALIASES"
    if not path.is_file():
        fail(f"缺少 {path}")
    aliases: dict[str, str] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        alias, target = (part.strip() for part in line.split("=", 1))
        aliases[alias] = target
    return aliases


def resolve(name: str, aliases: dict[str, str]) -> str:
    seen: set[str] = set()
    while name in aliases:
        if name in seen:
            fail(f"ALIASES 有环：{name}")
        seen.add(name)
        name = aliases[name]
    return name


def ether_commit(theme_root: Path) -> str:
    try:
        out = subprocess.run(
            ["git", "-C", str(theme_root), "rev-parse", "--short", "HEAD"],
            check=True,
            capture_output=True,
            text=True,
        )
    except (OSError, subprocess.CalledProcessError):
        return "unknown"
    commit = out.stdout.strip()
    return commit or "unknown"


def find_drawings(
    rows: list[tuple[str, str, list[str]]],
    theme_root: Path,
    aliases: dict[str, str],
) -> tuple[list[tuple[str, str, str, bytes]], list[tuple[str, str, str]]]:
    """返回 (命中的 Symbol, 候选名, 画稿相对名, 字节) 与 (Symbol, 名字, missing)。"""
    icon_dir = theme_root / "icons" / "ether"
    if not icon_dir.is_dir():
        fail(f"缺少 {icon_dir}")
    found: list[tuple[str, str, str, bytes]] = []
    missing: list[tuple[str, str, str]] = []
    for variant, name, candidates in rows:
        hit: tuple[str, str, bytes] | None = None
        for candidate in candidates:
            canonical = resolve(candidate, aliases)
            path = icon_dir / f"{canonical}.svg"
            if path.is_file():
                hit = (candidate, canonical, path.read_bytes())
                break
        if hit:
            found.append((variant, hit[0], hit[1], hit[2]))
        else:
            missing.append((variant, name, candidates[0] if candidates else "-"))
    return found, missing


def write_bundle(found: list[tuple[str, str, str, bytes]]) -> None:
    BUNDLE_DIR.mkdir(parents=True, exist_ok=True)
    wanted = {candidate for _, candidate, _, _ in found}
    for stale in BUNDLE_DIR.glob("*.svg"):
        if stale.stem not in wanted:
            stale.unlink()
    for _, candidate, _, data in found:
        (BUNDLE_DIR / f"{candidate}.svg").write_bytes(data)


def rewrite_table(text: str, names: list[str]) -> str:
    start = text.find(TABLE_OPEN)
    if start < 0:
        fail("symbol.rs 里找不到 BUNDLED 表头")
    body_start = start + len(TABLE_OPEN)
    end = text.find("\n];", body_start)
    if end < 0:
        fail("BUNDLED 表没有收尾 `];`")
    lines = "\n".join(
        f'    ("{name}", include_bytes!("symbol_icons/{name}.svg")),' for name in names
    )
    return text[:body_start] + lines + text[end:]


def rewrite_commit(text: str, commit: str) -> str:
    replacement = f"// 真源提交：{commit}（脚本同步，勿手改）。"
    if COMMIT_LINE.search(text):
        return COMMIT_LINE.sub(replacement, text, count=1)
    # 首次接入：插在文件第一段说明之后，紧跟第二个 `//` 空行之前。
    lines = text.splitlines()
    for i, line in enumerate(lines[:20]):
        if line.startswith("// 映射规则："):
            lines.insert(i, replacement)
            return "\n".join(lines) + ("\n" if text.endswith("\n") else "")
    fail("symbol.rs 文件头找不到插入提交号的位置")


def write_coverage(
    found: list[tuple[str, str, str, bytes]],
    missing: list[tuple[str, str, str]],
) -> None:
    hits = {variant: candidate for variant, candidate, _, _ in found}
    misses = {variant: candidate for variant, _, candidate in missing}
    lines = [
        "# Symbol\tfreedesktop 名\t状态",
        "# ether = 命中 ether-theme 画稿；missing = 本机宿主主题回退。名字取首个命中 / 首个候选。",
    ]
    for variant, winui_name, candidates in read_symbols():
        if variant in hits:
            lines.append(f"{winui_name}\t{hits[variant]}\tether")
        else:
            lines.append(f"{winui_name}\t{misses[variant]}\tmissing")
    COVERAGE.parent.mkdir(parents=True, exist_ok=True)
    COVERAGE.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    if len(sys.argv) != 2:
        fail("用法：python3 scripts/sync_symbol_icons.py <ether-theme 根>")
    theme_root = Path(sys.argv[1]).expanduser().resolve()
    aliases = read_aliases(theme_root)
    rows = read_symbols()
    found, missing = find_drawings(rows, theme_root, aliases)
    write_bundle(found)
    names = sorted({candidate for _, candidate, _, _ in found})
    text = SYMBOL_RS.read_text(encoding="utf-8")
    text = rewrite_table(text, names)
    text = rewrite_commit(text, ether_commit(theme_root))
    SYMBOL_RS.write_text(text, encoding="utf-8", newline="\n")
    write_coverage(found, missing)
    print(
        f"Symbol {len(rows)}：ether {len(found)}，missing {len(missing)}；"
        f"自带 {len(names)} 枚，{sum(len(data) for _, _, _, data in found)} 字节"
    )


if __name__ == "__main__":
    main()
