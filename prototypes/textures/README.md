# Prototype 7: textures (squished pixels)

A web page to try the art style of the textures before they go on the buildings. It uses the Townscaper method: a texture is a few large color pixels with very thin pixels between them, so the thin pixels look like outlines and joints. Results and screenshots: [results/index.html](results/index.html).

## Run

Open `index.html` in Chrome. There is no build step and no server.

```sh
open -a "Google Chrome" index.html
node check.js                       # checks the generators
```

## The idea: a squished pixel grid

A texture is a grid of logical pixels with uneven sizes: a list of column widths, a list of row heights (in cm), and a palette index for each cell. The 3 × 3 tile from the talk has columns and rows of [large, thin, large]:

- The 4 corners are large squares (for example 4 roof tiles, each a different shade of orange).
- The 4 edge middles are thin strips, and the center is a very small square. They get a dark color, so they look like outlines.

Each texture has two forms:

- **Baked:** a normal PNG at a selected number of texels per meter. Every logical pixel gets at least 1 pixel, so thin lines never disappear, also at low resolutions.
- **Compact:** a tiny PNG with 1 texel for each logical pixel, plus a JSON file with the column widths and row heights. In the game, the mesh UVs can put the thin texels on the panel edges, as Townscaper does. This form does not exist in the game yet.

## Textures

- **Brick:** brick size, joint, running or stack bond, a light top edge on each brick, 3 brick colors with variation.
- **Roof tiles:** tile size, dark outline, a light left side and a dark right side on each tile (so it looks curved), a dark overlap shadow at the top, a light lower lip, offset rows.
- **Plaster:** large blocks with a small color variation, and an outline at the panel edges.
- **Timber framing:** posts, rails, and plates around plaster infill, with an outline between beam and plaster. No diagonal braces, because a grid of rectangles cannot show diagonals.
- **Window:** one wall panel with frame, panes, bars, glass highlight, sill, and shutters. The wall around the window is transparent, so the window goes on top of any wall texture.
- **Door:** one wall panel with frame, planks, knob, and step. The wall around it is also transparent.

## Page

- **Left:** palette preset (warm, pastel, slate), texels per meter, logical pixel overlay, the wall textures of the two houses, a tab for each texture, and its settings.
- **Views:** the texture alone (optionally with the logical pixel grid), the texture tiled 3 × 3, the palette of the texture, and a front view of two houses. The left house shows its long side with the roof. The right house shows its gable end.
- **Buttons:** save the baked PNG, save the compact form, save all textures, save and load all settings as JSON, and reset the selected texture. The settings stay in localStorage.
- **URL settings** (for screenshots): `preset`, `tab`, `tpm`, `grid=1`, `wallA`, `wallB`, and `shot=texture|house` to show only one part of the page. With URL settings, the page does not use localStorage.

## Code

- `src/core.js`: the squished pixel grid, random numbers, colors, baking, and the compact form.
- `src/generators.js`: the 6 texture generators and their settings.
- `src/presets.js`: the palette presets.
- `src/house.js`: the house front view.
- `src/ui.js`: settings, views, saving, and loading.
- `check.js`: Node checks for all generators in all presets.

## Known limits

- Variation makes a new color for each shade, so the roof texture has about 100 colors. A fixed palette per material would keep this small, if the game needs it.
- The house view is flat. The roof of the left house is the roof texture made shorter, to look like a slope seen from the front.
- Window and door panels use the panel size of the window texture in the house view.
