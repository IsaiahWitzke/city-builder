#!/bin/sh
# Copies the models this prototype uses from asset-library/ (not in git) into assets/.
set -e
cd "$(dirname "$0")/.."
TOWN=../../asset-library/kenney/fantasy-town-kit

mkdir -p assets/town/Textures
for name in wall wall-door wall-window-shutters wall-window-small wall-wood wall-wood-window-shutters wall-wood-window-small \
    wall-wood-detail-cross roof-high roof-high-left roof-high-right roof-high-gable roof-high-corner roof-high-cornerinner chimney; do
    cp "$TOWN/Models/GLB format/$name.glb" assets/town/
done
cp "$TOWN/Models/GLB format/Textures/colormap.png" assets/town/Textures/
cp "$TOWN/License.txt" assets/town/
