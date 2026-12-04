"""从官方固定版本生成演示 OTF 子集；fontTools==4.60.1，不修改 UI 字体内核。"""
from datetime import datetime, timezone
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import json
import re
import urllib.request

import fontTools
from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent
ASSETS = ROOT / "assets"
COMMIT = "523d033d6cb47f4a80c58a35753646f5c3608a78"
UPSTREAM = f"https://raw.githubusercontent.com/notofonts/noto-cjk/{COMMIT}/"
FONT_URL = UPSTREAM + "Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Regular.otf"
LICENSE_URL = UPSTREAM + "LICENSE"
OUTPUT_NAME = "xor-ui-demo-sans.otf"
FAMILY = "Xor UI Demo Sans"


def download(url):
    request = urllib.request.Request(url, headers={"User-Agent": "Xor-UI-font-provenance"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def characters():
    # GB2312 编码表由 Python 标准库提供；不额外复制外部字符清单或子集算法。
    codes = set(range(0x20, 0x7F)) | set(range(0xA0, 0x100))
    for lead in range(0xA1, 0xF8):
        for trail in range(0xA1, 0xFF):
            try:
                codes.update(map(ord, bytes([lead, trail]).decode("gb2312")))
            except UnicodeDecodeError:
                pass  # GB2312 未分配的双字节位置，不是缺失字形。
    for path in sorted([ROOT.parent / "minimal.rs", *ROOT.rglob("*.rs")]):
        source = path.read_text(encoding="utf-8")
        for literal in re.findall(r'"(?:\\.|[^"\\])*"', source):
            codes.update(ord(char) for char in literal if char.isprintable())
    return codes


def main():
    if fontTools.__version__ != "4.60.1":
        raise RuntimeError("请使用固定 fontTools==4.60.1 以便复现")
    source = download(FONT_URL)
    license_bytes = download(LICENSE_URL)
    if b"SIL OPEN FONT LICENSE Version 1.1" not in license_bytes:
        raise RuntimeError("上游许可证不是已核验的 OFL 1.1")
    manifest_path = ASSETS / "font-provenance.json"
    if manifest_path.exists():
        previous = json.loads(manifest_path.read_text(encoding="utf-8"))
        if sha256(source).hexdigest() != previous["upstream"]["sha256"]:
            raise RuntimeError("固定版本源字体 SHA256 与已登记值不一致")
        if sha256(license_bytes).hexdigest() != previous["license"]["sha256"]:
            raise RuntimeError("固定版本 OFL SHA256 与已登记值不一致")
    font = TTFont(BytesIO(source), recalcTimestamp=False)
    version = font["name"].getDebugName(5)
    copyrights = sorted({record.toUnicode() for record in font["name"].names if record.nameID == 0})
    requested = characters()
    available = set(font.getBestCmap())
    missing = requested - available
    if missing:
        raise RuntimeError("上游缺少请求字形：" + ",".join(f"U+{code:04X}" for code in sorted(missing)))
    options = subset.Options()
    options.name_IDs = ["*"]
    options.name_legacy = True
    options.name_languages = ["*"]
    options.notdef_outline = True
    # 工具会额外补 bidi 镜像码位；原字体未提供的镜像不强造。
    # 自己请求的全部字符已在上面准入，输出后仍逐一核对，不静默丢字。
    options.ignore_missing_unicodes = True
    tool = subset.Subsetter(options=options)
    tool.populate(unicodes=requested)
    tool.subset(font)
    # 派生字体不用原字体家族名；保留原版权、版本与 OFL 元数据。
    replacements = {1: FAMILY, 2: "Regular", 3: "XorUIDemoSans-Regular-1.0",
                    4: FAMILY + " Regular", 6: "XorUIDemoSans-Regular",
                    16: FAMILY, 17: "Regular"}
    for record in font["name"].names:
        if record.nameID in replacements:
            record.string = replacements[record.nameID].encode(record.getEncoding())
    if "CFF " in font:
        cff = font["CFF "].cff
        cff.fontNames = ["XorUIDemoSans-Regular"]
        top = cff.topDictIndex[0]
        top.FamilyName = FAMILY
        top.FullName = FAMILY + " Regular"
    ASSETS.mkdir(parents=True, exist_ok=True)
    output = ASSETS / OUTPUT_NAME
    font.save(output, reorderTables=True)
    font.close()
    binary = output.read_bytes()
    if len(binary) >= 5 * 1024 * 1024:
        raise RuntimeError("演示字体超过 5 MiB 预算")
    check = TTFont(BytesIO(binary))
    actual = set(check.getBestCmap())
    if not requested <= actual:
        raise RuntimeError("子集输出丢失已请求的 Unicode 字形")
    check.close()
    (ASSETS / "OFL.txt").write_bytes(license_bytes)
    (ASSETS / "FONT-COPYRIGHT.txt").write_text("\n".join(copyrights) + "\n", encoding="utf-8")
    (ASSETS / "font-codepoints.txt").write_text(
        "\n".join(f"U+{code:04X}" for code in sorted(actual)) + "\n", encoding="utf-8")
    manifest = {
        "generated_utc": datetime.now(timezone.utc).isoformat(),
        "upstream": {"project": "notofonts/noto-cjk", "release": "Sans2.004", "commit": COMMIT,
                     "url": FONT_URL, "version": version, "bytes": len(source),
                     "sha256": sha256(source).hexdigest()},
        "license": {"spdx": "OFL-1.1", "url": LICENSE_URL,
                    "sha256": sha256(license_bytes).hexdigest(), "copyright": copyrights},
        "derived": {"family": FAMILY, "file": OUTPUT_NAME, "bytes": len(binary),
                    "sha256": sha256(binary).hexdigest(), "unicode_count": len(actual),
                    "unavailable_bidi_additions": [f"U+{code:04X}" for code in sorted(tool.unicodes_missing)],
                    "coverage": "ASCII、Latin-1、GB2312及当前Rust示例字面量；不是完整CJK字库"},
        "tool": {"name": "fontTools", "version": fontTools.__version__,
                 "source": "https://github.com/fonttools/fonttools/tree/4.60.1"},
        "changes": ["按声明Unicode集合子集化并保留整形闭包/缺字轮廓",
                    "派生家族/完整/PostScript名称改为Xor UI Demo Sans", "原版权及OFL元数据保留"],
    }
    manifest_path.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(manifest, ensure_ascii=True))


if __name__ == "__main__":
    main()
