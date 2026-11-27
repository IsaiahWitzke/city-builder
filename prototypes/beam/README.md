# Beam: chamfer and weighted normals

One generated beam, to learn how beveled edges and weighted normals look. A three.js page with live settings. Next steps add a wood shader, outlines, and the light of the reference image.

## Run

```sh
open -a "Google Chrome" index.html   # three.js and lil-gui come from a CDN, so an internet connection is necessary
node check.js
```

URL settings (for screenshots): every setting name, for example `?compare=1&segments=3&hideGui=1`.

## Geometry

`beam.js` makes a box along z. Each surface point is a point on an inner box (the box made smaller by the bevel size) plus the bevel size times a direction:

- 6 flat faces, 12 edge strips, and 8 corner patches.
- **Bevel segments:** 1 gives a chamfer (one flat, angled face on each edge). More segments give a round edge.
- **Length segments:** divide the long faces, so that a vertex shader can bend the beam later. A fragment shader cannot change the silhouette.

## Normals

- **Flat:** each triangle has its own normal. The chamfer shows as a hard, separate face.
- **Smooth:** the average of the triangle normals around each point. The large faces also bend, so they get dark gradients.
- **Weighted:** the same, but each triangle counts with area^power. Large faces stay flat, and the thin bevel faces take all of the curve. A chamfer with 1 segment then looks round. This is what Blender's Weighted Normal modifier does. Power 4 keeps the large faces within 0.5° of flat.

## Outlines (`outline.js`)

A post-process outline with wobble (noise) and an optional "boil" (the noise changes a few times per second, as in hand-drawn animation):

- The scene is also drawn into a normal and depth buffer. A full-screen shader draws a line where the depth or the normal changes quickly. Noise moves the sample position and changes the line width, so the lines wiggle. It also finds the line where the beam touches the ground and sharp creases (the flat chamfer shows small crease marks).
- **Noise space:** by default the noise comes from the world position, rebuilt from the depth buffer, so the wobble stays at the same places on the object when the camera moves. Each pixel uses the nearest surface within one line width, so a silhouette line takes its wobble from the object in front and not from the ground behind it. `noiseSpace=screen` uses the screen position instead, for comparison. Then the wobble moves when the camera moves.
- The outline rounds the corners of a 1-segment chamfer, so the faceted silhouette almost does not show.

An inverted hull (a larger copy of the mesh with only its back faces drawn) was also tried. It draws only the silhouette, the ground hides the line where the beam sits on it, and it needs many vertices to wobble. So it was removed.

## Checks (`node check.js`)

- The mesh is closed: every edge is used once in each direction, for 1, 2, and 4 bevel segments and 1 and 5 length segments.
- All points are inside the beam size.
- The top face is straight up with flat normals, bends by more than 20° with smooth normals, and stays within 0.5° with weighted normals.
