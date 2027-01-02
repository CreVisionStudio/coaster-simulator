"""Bake the sloping console display from the packaged HUD font."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont


def atlas():
    root = Path(__file__).resolve().parents[2]
    states = [
        ("開園前", "Before open"), ("閉園", "Closed"),
        ("乗車案内", "Boarding guide"), ("乗車中", "Boarding"),
        ("ゲート閉", "Close gate"), ("合図待ち", "Signal?"),
        ("発車可能", "Ready"), ("走行中", "Running"),
        ("巻き上げ中", "Winding"), ("モーター巻き上げ", "Motor lift"),
        ("降車案内", "Alighting"), ("降車中", "Alighting"),
    ]
    for capacity in (8, 12):
        for n in range(capacity+1):
            states.append((f"安全バー確認 {n}/{capacity}", f"Bar check {n}/{capacity}"))
    sheet = Image.new("RGB", (2048, 2176), "#061817")
    draw = ImageDraw.Draw(sheet)
    for index, labels in enumerate(states):
        for language, text in enumerate(labels):
            cell = 2*index + language
            x, y = (cell%4)*512, (cell//4)*128
            font = ImageFont.truetype(str(root/"font.otf"), 72)
            size = min(72, int(72*464/font.getlength(text)))
            font = font.font_variant(size=size)
            l,t,r,b = font.getbbox(text)
            draw.text((x+256-(l+r)//2, y+64-(t+b)//2), text, "#91ffb6", font)
            for offset in (5, 122):
                draw.line((x+12, y+offset, x+499, y+offset), "#17493f", 2)
    assert len(states) * 2 == (sheet.width//512) * (sheet.height//128)
    return sheet


if __name__ == "__main__":
    atlas().save(Path(__file__).resolve().parents[1]/"src"/"console.png")
