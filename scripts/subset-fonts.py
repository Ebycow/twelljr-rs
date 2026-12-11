#!/usr/bin/env python3
"""画面に同梱する書体を、使う字だけに絞って ui/src/fonts に woff2 で置く。
フォント設定のゴシック (BIZ UDゴシック / BIZ UDPゴシック)・明朝 (BIZ UD明朝 / BIZ UDP明朝)・丸ゴシック (Zen Maru Gothic)。
明朝・丸ゴシックはその設定を選んだときだけブラウザが読み込む (styles/base.css の @font-face)。

ブラウザによって使える書体が違い (Safari はダウンロードした書体を使わない)、twips の座標で置いた字がずれるため、
どこでも同じ書体で描くよう同梱する。語句や画面の文言を変えたら、作り直す。

    pip install fonttools brotli
    python3 scripts/subset-fonts.py <下の ttf をまとめて置いたフォルダ>

ttf はどれも SIL Open Font License 1.1:
    https://github.com/googlefonts/morisawa-biz-ud-gothic の fonts/ttf
    https://github.com/googlefonts/morisawa-biz-ud-mincho の fonts/ttf
    https://github.com/google/fonts の ofl/zenmarugothic
"""

import sys
from pathlib import Path

from fontTools import subset

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "ui" / "src" / "fonts"
FONTS = [
    "BIZUDGothic-Regular",
    "BIZUDGothic-Bold",
    "BIZUDPGothic-Regular",
    "BIZUDPGothic-Bold",
    "BIZUDMincho-Regular",
    "BIZUDMincho-Bold",
    "BIZUDPMincho-Regular",
    "BIZUDPMincho-Bold",
    "ZenMaruGothic-Regular",
    "ZenMaruGothic-Bold",
]

# 語句・画面の文言・メッセージがある所
SOURCES = [
    ROOT / "crates" / "twelljr-core" / "assets",
    ROOT / "crates" / "twelljr-core" / "src",
    ROOT / "crates" / "twelljr-app" / "src",
    ROOT / "crates" / "twelljr-web" / "src",
    ROOT / "src-tauri" / "src",
    ROOT / "ui" / "src",
]
# 打つ字・メモ欄に入りそうな字は、ソースになくても入れる
RANGES = [
    (0x20, 0x7E),  # ASCII
    (0xA0, 0xFF),  # Latin-1 の記号
    (0x2010, 0x2312),  # 句読点・矢印・数学記号など
    (0x2460, 0x24FF),  # 丸数字
    (0x2500, 0x27BF),  # 罫線・図形・記号
    (0x3000, 0x30FF),  # 和文の記号・ひらがな・カタカナ
    (0xFF01, 0xFF9F),  # 全角英数・半角カナ
]


def chars() -> str:
    cs = set()
    for src in SOURCES:
        for p in src.rglob("*"):
            if p.is_file() and p.suffix in {".json", ".rs", ".ts", ".tsx", ".css", ".txt"}:
                cs |= set(p.read_text(encoding="utf-8", errors="ignore"))
    for lo, hi in RANGES:
        cs |= {chr(c) for c in range(lo, hi + 1)}
    return "".join(sorted(c for c in cs if ord(c) >= 0x20))


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    src = Path(sys.argv[1])
    text = chars()
    OUT.mkdir(parents=True, exist_ok=True)
    for name in FONTS:
        opts = subset.Options()
        opts.flavor = "woff2"
        opts.layout_features = ["*"]  # palt (かなを詰める) と hwid (英字を半角に) を残す
        opts.hinting = False
        opts.name_IDs = ["*"]
        opts.name_languages = ["*"]
        font = subset.load_font(str(src / f"{name}.ttf"), opts)
        s = subset.Subsetter(opts)
        s.populate(text=text)
        s.subset(font)
        out = OUT / f"{name}.woff2"
        subset.save_font(font, str(out), opts)
        print(f"{out.relative_to(ROOT)}: {out.stat().st_size // 1024} KiB")
    print(f"{len(text)} 字")


if __name__ == "__main__":
    main()
