"""Renode capture sequence for Penrose Tiler (not yet run).

Run from xous-dev-toolkit:
    python3 scripts/renode_capture.py --app penrose --script ../precursor-penrose/capture.py

Contract: run(ctl, outdir) -> number of failed steps. The app is already launched.
"""
import os


def run(ctl, outdir) -> int:
    failures = 0

    def shot(name):
        nonlocal failures
        if not ctl.try_screenshot(os.path.join(outdir, name)):
            failures += 1

    shot("01_menu.png")
    ctl.timed_key("Up", after=0.5)      # wraps to Generate
    ctl.inject_line("")                 # Enter: level 4 decagon
    ctl.sleep(2.0)
    shot("02_decagon_l4.png")
    ctl.timed_key("Up", after=2.0)      # level 5
    shot("03_decagon_l5.png")
    ctl.timed_key("BackSpace", after=1.0)   # back to the menu
    ctl.timed_key("Down", after=0.5)    # wraps to Seed
    ctl.timed_key("Right", after=0.5)   # Star
    ctl.timed_key("Up", after=0.5)
    ctl.inject_line("")
    ctl.sleep(2.0)
    shot("04_star.png")
    return failures
