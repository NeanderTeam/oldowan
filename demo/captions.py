#!/usr/bin/env python3
"""Derives caption segments from the tape and prints "start end text" lines.

Markers in the tape look like `# @caption N <text>`. Time is the budget of
the visible part of the tape (Sleep + Type chars * TypingSpeed), scaled so
the total matches the real duration of the recording (argv[2], seconds).
Usage: captions.py demo/anchor.tape <video-duration>
"""
import re
import sys

tape, total = sys.argv[1], float(sys.argv[2])
speed, t, visible, marks = 0.04, 0.0, False, []


def secs(v):
    return float(v[:-2]) / 1000 if v.endswith("ms") else float(v.rstrip("s"))


for line in open(tape, encoding="utf-8"):
    line = line.rstrip("\n")
    if m := re.match(r"Set TypingSpeed (\S+)", line):
        speed = secs(m[1])
    elif line == "Show":
        visible = True
    elif line == "Hide":
        visible = False
    elif m := re.match(r"# @caption (\d) (.+)$", line):
        marks.append((t, m[2]))
    elif visible and (m := re.match(r"Sleep (\S+)", line)):
        t += secs(m[1])
    elif visible and (m := re.match(r'Type(?:@(\S+))? "(.*)"', line)):
        t += len(m[2]) * (secs(m[1]) if m[1] else speed)

if not marks:
    sys.exit("no @caption markers in the tape")
scale = total / t
if not 0.9 < scale < 1.1:
    sys.exit(f"tape budget {t:.1f}s and recording {total:.1f}s disagree; re-record")
bounds = [m[0] * scale for m in marks] + [total]
bounds[0] = 0.0
for i, (_, text) in enumerate(marks):
    print(f"{bounds[i]:.2f} {bounds[i + 1]:.2f} {text}")
