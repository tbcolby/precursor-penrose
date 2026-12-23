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

    ctl.sleep(4.0)
    shot("01_home.png")
    ctl.inject_key(" ")
    ctl.sleep(1.0)
    shot("02_stars.png")
    ctl.timed_key("Right", after=1.0)
    ctl.inject_key("n")                 # somewhere far
    ctl.sleep(1.0)
    shot("03_laying.png")
    ctl.sleep(4.0)
    shot("04_far.png")
    return failures
