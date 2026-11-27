#!/bin/sh
# Copies the whole Kenney Fantasy Town kit from asset-library/ (not in git) into assets/town, so that the
# piece library can use any of its models.
set -e
cd "$(dirname "$0")/.."
TOWN=../../asset-library/kenney/fantasy-town-kit

mkdir -p assets/town/Textures
cp "$TOWN/Models/GLB format/"*.glb assets/town/
cp "$TOWN/Models/GLB format/Textures/colormap.png" assets/town/Textures/
cp "$TOWN/License.txt" assets/town/
