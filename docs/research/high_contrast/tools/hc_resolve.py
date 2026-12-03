"""解析 XAML 主题字典的 HighContrast 段，把每个键沿 ThemeResource/StaticResource 链解析到终端值。
用法: python -I hc_resolve.py <os_themeresources.xaml> <winui2_dir> <out.json>
"""
import json, re, sys, os

KEY = re.compile(r'x:Key="([^"]+)"')
TAG = re.compile(r'<\s*([\w:]+)')
REF = re.compile(r'\{(?:ThemeResource|StaticResource)\s+([^}\s]+)\s*\}')

def parse(path, label):
    """返回 {dict_name: {key: entry}}；dict_name ∈ HighContrast / Default / Light / Global。"""
    lines = open(path, encoding='utf-8-sig').read().split('\n')
    out = {'Global': {}, 'HighContrast': {}, 'Default': {}, 'Light': {}, 'Dark': {}}
    depth_rd = 0
    theme_at = {}  # rd 深度 -> 名
    i = 0
    while i < len(lines):
        ln = lines[i]
        s = ln.strip()
        m = re.match(r'<ResourceDictionary\s+x:Key="(\w+)"\s*>', s)
        if s.startswith('<ResourceDictionary') and not s.endswith('/>'):
            depth_rd += 1
            if m:
                theme_at[depth_rd] = m.group(1)
        elif s.startswith('</ResourceDictionary>'):
            theme_at.pop(depth_rd, None)
            depth_rd -= 1
        else:
            km = KEY.search(s)
            tm = TAG.match(s)
            if km and tm:
                # 合并多行元素直到闭合
                buf = s; j = i
                while not (buf.endswith('/>') or re.search(r'</[\w:]+>\s*$', buf)) and j + 1 < len(lines):
                    j += 1; buf += ' ' + lines[j].strip()
                cur = None
                for d in sorted(theme_at, reverse=True):
                    cur = theme_at[d]; break
                bucket = cur if cur in out else 'Global'
                tag = tm.group(1)
                e = {'tag': tag, 'line': i + 1, 'file': label, 'raw': buf}
                if tag == 'StaticResource':
                    rk = re.search(r'ResourceKey="([^"]+)"', buf)
                    e['ref'] = rk.group(1) if rk else None
                else:
                    cm = re.search(r'\sColor="([^"]+)"', buf)
                    if cm:
                        rm = REF.match(cm.group(1))
                        if rm: e['ref'] = rm.group(1)
                        else: e['lit'] = cm.group(1)
                    else:
                        vm = re.search(r'>([^<]*)</', buf)
                        if vm: e['lit'] = vm.group(1).strip()
                        else:
                            rm = REF.search(buf)
                            if rm and tag != 'Style': e['ref'] = rm.group(1)
                    om = re.search(r'\sOpacity="([^"]+)"', buf)
                    if om: e['opacity'] = om.group(1)
                bucket_d = out[bucket]
                if km.group(1) not in bucket_d:
                    bucket_d[km.group(1)] = e
                i = j
        i += 1
    return out

def resolve(key, scopes, seen=None):
    """scopes: 依次查找的字典列表。返回 (terminal, chain)。"""
    seen = seen or set()
    chain = []
    k = key
    while True:
        if k in seen:
            return ('循环:' + k, chain)
        seen.add(k)
        if k.startswith('SystemColor') and k.endswith('Color'):
            return (k, chain)
        hit = None
        for sc in scopes:
            if k in sc:
                hit = sc[k]; break
        if hit is None:
            return ('未定义:' + k, chain)
        chain.append({'key': k, 'at': f"{hit['file']}:{hit['line']}", 'opacity': hit.get('opacity')})
        if 'ref' in hit and hit['ref']:
            k = hit['ref']; continue
        return (hit.get('lit', '(无字面值)'), chain)

def main():
    os_path, wdir, outp = sys.argv[1:4]
    osd = parse(os_path, 'A')
    common = parse(os.path.join(wdir, 'Common_themeresources_any.xaml'), 'C:Common_themeresources_any.xaml')
    result = {}
    os_scopes = [osd['HighContrast'], osd['Global']]
    result['A'] = {k: dict(zip(('terminal', 'chain'), resolve(k, os_scopes))) for k in osd['HighContrast']}
    for fn in sorted(os.listdir(wdir)):
        if not fn.endswith('.xaml') or fn.startswith('Common_themeresources_any'):
            continue
        d = parse(os.path.join(wdir, fn), 'C:' + fn)
        scopes = [d['HighContrast'], d['Global'], common['HighContrast'], common['Global']] + os_scopes
        result['C:' + fn] = {k: dict(zip(('terminal', 'chain'), resolve(k, scopes))) for k in d['HighContrast']}
    json.dump(result, open(outp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    for f, m in result.items():
        print(f, len(m))

if __name__ == '__main__':
    main()
