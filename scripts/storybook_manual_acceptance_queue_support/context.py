from __future__ import annotations
from pathlib import Path


MANIFEST_PATH = Path("docs/storybook-77ui-interaction-manifest.json")
OPEN_WINDOW_PREFIX = (
    "rtk cargo run --release -p katana-ui-core-storybook --bin "
    "katana-ui-core-storybook --locked -- --open-window"
)
MANUAL_GATE = "do not proceed to the next UI until this page is approved"
