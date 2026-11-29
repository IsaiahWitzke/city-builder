# Agent notes

## Headless Chrome screenshots (`prototypes/beam`)

The beam prototype (`prototypes/beam/index.html`) draws a frame only when something changes. Anything that moves makes it draw every frame. Then headless Chrome's `--virtual-time-budget` never runs out, and the screenshot command hangs. Before you take a headless screenshot, turn off everything that moves, with URL settings:

- `townWalk=0`: the walking meeples in the town view (`view=town`). They walk by default, so you must always set this for the town.
- `windTurn=0`: the windmill sails (the windmill in the town view). They are off by default; set this anyway, in case the default changes.
- `bakerySmoke=0`: the chimney smoke of the bakery (the bakery in the town view). It is off by default; set this anyway, in case the default changes.
- `boil=0`: the outline boil (the line noise redrawn a few times per second). It is off by default.

If you add something new that moves, add its setting to this list.

Example (from `prototypes/beam`):

```sh
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu-sandbox \
  --use-angle=swiftshader --enable-unsafe-swiftshader --allow-file-access-from-files \
  --window-size=1000,700 --virtual-time-budget=15000 --screenshot=/tmp/town.png \
  "file://$PWD/index.html?view=town&hideGui=1&townWalk=0&windTurn=0&bakerySmoke=0&boil=0"
```

- `hideGui=1` hides the settings panel. `cam=x,y,z` and `target=x,y,z` set the camera.
- To see console and shader errors, add `--enable-logging=stderr --v=0` and search stderr for `CONSOLE` lines.
- Headless Chrome draws only a few frames, so it cannot show motion. To check that something moves, compare a screenshot with the motion off and one with it on.
