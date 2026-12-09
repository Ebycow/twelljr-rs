"""原版 TWellJR.exe の画面の部品一覧を出す (porting.md の抜けを探すため)。

../analysis/forms/forms.json (フォームとメニューの定義) と ../analysis/pseudo.txt (P-code の手続き) から、
フォームごとにメニュー・操作できる部品・イベント手続きを並べ、移植版のソースと porting.md に
その手続き名が一度も出てこないものを最後にまとめる。

  python3 scripts/original-inventory.py            # 一覧と、名前の出てこない手続き
  python3 scripts/original-inventory.py --missing  # 名前の出てこない手続きだけ
"""

import collections
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ANALYSIS = ROOT.parent / "analysis"
# 全国ランキング・記録送付は省略 (porting.md の D)
SKIP = {"frmWebrkg", "frmLoad", "FormSoufu", "frmCopyOK"}
INTERACTIVE = {"CommandButton", "CheckBox", "OptionButton", "TextBox", "ComboBox", "ListBox", "HScrollBar", "VScrollBar", "Timer", "PictureBox", "Frame"}


def base(name):
    return re.sub(r"\(\d+\)$", "", name)


def main():
    forms = json.loads((ANALYSIS / "forms" / "forms.json").read_text(encoding="utf-8"))
    procs = collections.defaultdict(set)
    for line in (ANALYSIS / "pseudo.txt").read_text(encoding="utf-8").splitlines():
        m = re.match(r"PROC (\w+)\.(\w+) ", line)
        if m and not m.group(2).startswith("proc_"):
            procs[m.group(1)].add(m.group(2))
    src = "".join(p.read_text(encoding="utf-8") for p in ROOT.rglob("*.rs") if "target" not in p.parts)
    src += "".join(p.read_text(encoding="utf-8") for p in (ROOT / "ui" / "src").rglob("*.ts*"))
    src += (ROOT / "docs" / "porting.md").read_text(encoding="utf-8")
    only_missing = "--missing" in sys.argv
    missing_all = []
    for f in forms:
        name = f["name"]
        out = []
        out.append(f"\n=== {name}  \"{f.get('props', {}).get('Caption', '')}\"")

        def menus(ms, depth=0):
            for m in ms:
                p = m.get("props", {})
                if p.get("Separator"):
                    out.append("  " + "  " * depth + "----")
                    continue
                flags = " ".join(f"{k}={p[k]}" for k in ("Shortcut", "Visible", "Enabled", "Checked") if k in p)
                out.append("  " + "  " * depth + f"[menu] {m['name']} \"{p.get('Caption', '')}\" {flags}".rstrip())
                menus(m.get("menus", []), depth + 1)

        menus(f.get("menus", []))
        kids = []

        def walk(c):
            for ch in c.get("children", []):
                kids.append(ch)
                walk(ch)

        walk(f)
        seen = set()
        for c in kids:
            if c["type"] in INTERACTIVE and (base(c["name"]), c["type"]) not in seen:
                seen.add((base(c["name"]), c["type"]))
                n = sum(1 for x in kids if base(x["name"]) == base(c["name"]))
                out.append(f"  [{c['type']}] {base(c['name'])}{'×' + str(n) if n > 1 else ''} \"{c.get('props', {}).get('Caption', '')}\"")
        out.append("  events: " + ", ".join(sorted(procs.get(name, []))))
        if not only_missing:
            print("\n".join(out))
        if name in SKIP:
            continue
        for e in sorted(procs.get(name, [])):
            key = e[: -len("_Click")] if e.startswith("mnu") and e.endswith("_Click") else e
            if e.startswith("Form_FormEvent") or e.startswith("mnu"):
                # フォームのイベント (Load・KeyDown など) とメニューは番号・名前でなく中身で追っている
                continue
            if key not in src and f"{name}.{e}" not in src:
                missing_all.append(f"{name}.{e}")
    print("\n# 移植版のソース・porting.md に名前の出てこない手続き")
    for m in missing_all:
        print(m)


if __name__ == "__main__":
    main()
