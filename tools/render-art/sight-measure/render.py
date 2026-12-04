"""Rebuild the sighting frames from one photograph and one projected pencil span."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
FRAMES = HERE.parents[2] / "content/studio/foundations/measure/hand-studies/measure"
WIDTH, HEIGHT = 768, 576
LEFT, RIGHT, TOP = 68, 698, 177
SPAN = (RIGHT - LEFT) // 3
TAPE = TOP + SPAN
TIP_X = (LEFT + RIGHT) // 2
WRONG = SPAN + 46
INK = "#182d36"
BLUE = "#114963"

# A single drawn hand identifies the near edge of the thumbnail, including when
# the entire pencil and grip turn together. The target photograph stays fixed.
DEFS = """
<defs>
  <g id="pencil">
    <path d="M0,0 -5,22 5,22 Z" fill="#eac599" stroke="#433832" stroke-width="1.5"/>
    <path d="M0,0 -1.8,8 1.8,8 Z" fill="#202421"/>
    <path d="M-5,22 H5 V290 Q0,294 -5,290 Z" fill="#467164" stroke="#253c35" stroke-width="1.6"/>
    <path d="M-2,23 V289" stroke="#a6b8a0" stroke-width="1.2"/>
  </g>
  <g id="palm" fill="#e1b598" stroke="#644f46" stroke-width="2.5">
    <path d="M-10,18 C-19,4 -13,-10 -4,-13 Q9,-19 20,-7 L41,15
      Q47,21 52,34 L77,84 L43,103 L22,69 Q11,64 2,51 Z"/>
    <path d="M12,7 Q25,5 33,18 L45,34 M17,19 Q29,18 35,28
      M20,31 Q35,30 40,44" fill="none" stroke="#9c7663" stroke-width="2"/>
  </g>
  <g id="thumb" stroke="#644f46" stroke-width="2">
    <path d="M-12,6 Q-11,-6 1,-6 Q12,-5 16,9 L27,37 Q26,51 17,55
      Q8,56 0,40 L-10,19 Q-14,12 -12,6 Z" fill="#ebc6aa"/>
    <path d="M-9,7 Q-8,0 0,0 Q7,0 9,7 L11,19 Q2,23 -7,20 Z"
      fill="#f5ded0" stroke="#916f65" stroke-width="1.4"/>
    <path d="M-5,1 Q0,-1 5,1" fill="none" stroke="#293e40" stroke-width="2.5"/>
  </g>
</defs>"""


def pencil(x, y, span, horizontal=False):
    turn = "rotate(-90)" if horizontal else ""
    return f"""<g transform="translate({x} {y}) {turn}">
      <use href="#palm" y="{span}"/><use href="#pencil"/><use href="#thumb" y="{span}"/>
    </g>"""


def bars(x1, x2, y):
    return (f'<path d="M{x1},{y} H{x2} M{x1},{y-7} v14 M{x2},{y-7} v14" '
            f'fill="none" stroke="{BLUE}" stroke-width="3"/>')


def frame(number, left_hand):
    mirror = 'translate(768 0) scale(-1 1)' if left_hand else ''
    # The top edge of this strip is the stationary lower landmark in every panel.
    scene = f'<rect x="{LEFT+1}" y="{TAPE}" width="{RIGHT-LEFT-2}" height="18" fill="#343b3e"/>'
    if number in (1, 2, 3):
        scene += pencil(TIP_X, TOP, WRONG if number < 3 else SPAN)
    elif number == 4:
        scene += pencil(TIP_X, TOP, SPAN, horizontal=True)
    elif number >= 5:
        scene += pencil(LEFT, 286, SPAN, horizontal=True)
    if number == 2:
        scene += (f'<path d="M{TIP_X-33},{TOP+WRONG} V{TAPE+4} m-6,8 6,-8 6,8" '
                  f'fill="none" stroke="{BLUE}" stroke-width="3"/>')
    if number in (1, 2, 3):
        scene += (f'<path d="M{TIP_X-25},{TOP} h-20 M{TIP_X-25},{TAPE} h-20" '
                  f'stroke="{BLUE}" stroke-width="3"/>')
    if number == 6:
        scene += ''.join(bars(LEFT + n * SPAN, LEFT + (n+1) * SPAN, 332) for n in range(3))
    titles = ["Find the two landmarks", "Set the tip at the top", "Check the thumbnail",
              "Move only the thumb", "Turn the fixed span", "Slide to the near edge",
              "Count the spans across"]
    subtitles = ["Top of the box  ·  top of the dark strip", "The thumbnail still sits below the strip.",
                 "Move the nail toward the tip until it meets the strip.",
                 "The near edge of the thumbnail meets the top of the strip.",
                 "The tip and the nail turn together by a quarter-turn.",
                 "Keep the same eye position and arm length.",
                 "Each pair of ticks is one tip-to-thumbnail span."]
    labels = ''
    if number == 6:
        for i in range(3):
            x = LEFT + (i + 0.5) * SPAN
            if left_hand:
                x = WIDTH - x
            labels += (f'<circle cx="{x}" cy="356" r="13" fill="{BLUE}"/>'
                       f'<text x="{x}" y="362" text-anchor="middle" fill="white" font-size="18">{i+1}</text>')
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}">
      {DEFS}<g transform="{mirror}">{scene}</g>
      <g font-family="DejaVu Sans,sans-serif">{labels}
      <rect width="{WIDTH}" height="78" fill="#faf6ea"/>
      <text x="24" y="32" font-size="24" fill="{INK}">{titles[number]}</text>
      <text x="24" y="61" font-size="18" fill="{INK}">{subtitles[number]}</text></g></svg>"""


def render():
    names = [f"{{hand}}-{i}.jpg" for i in range(6)] + ["count-{hand}.jpg"]
    with TemporaryDirectory() as temp:
        tmp = Path(temp)
        for left_hand in (False, True):
            hand = "left" if left_hand else "right"
            for index, name in enumerate(names):
                svg = tmp / "overlay.svg"
                svg.write_text(frame(index, left_hand))
                overlay = tmp / "overlay.png"
                subprocess.run(["rsvg-convert", str(svg), "-o", str(overlay)], check=True)
                background = [str(HERE / "target.jpg")]
                if left_hand:
                    background.append("-flop")
                subprocess.run(["magick", *background, str(overlay), "-composite", "-strip",
                                "-quality", "92", str(FRAMES / name.format(hand=hand))], check=True)


if __name__ == "__main__":
    render()
