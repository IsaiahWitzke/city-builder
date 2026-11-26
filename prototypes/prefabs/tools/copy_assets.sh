#!/bin/sh
# Copies the models this prototype uses from asset-library/ (not in git) into assets/.
set -e
cd "$(dirname "$0")/.."
LIB=../../asset-library
KENNEY=$LIB/kenney
AVRAMANIA=$LIB/avramania/free-collection/Avramania_Free_Collection

copy() {
    src=$1
    dest=assets/$2
    shift 2
    mkdir -p "$dest"
    for name in "$@"; do
        cp "$src/$name.glb" "$dest/"
    done
    if [ -d "$src/Textures" ]; then
        mkdir -p "$dest/Textures"
        cp "$src"/Textures/*.png "$dest/Textures/"
    fi
}

copy "$KENNEY/retro-fantasy-kit/Models/GLB format" retro \
    wall wall-door wall-window wall-paint wall-paint-door wall-paint-window wall-gate wall-low \
    wall-pane-painted-wood wall-pane-painted-wood-window wall-pane-painted-wood-door wall-pane-wood wall-pane-wood-window \
    structure structure-pole structure-poles structure-wall structure-cross wood-floor floor \
    roof roof-corner roof-edge roof-side roof-high-side ladder pulley pulley-crate fence fence-wood \
    bricks barrels detail-barrel detail-crate detail-crate-small detail-crate-ropes overhang column-wood tree-large tree-shrub
cp "$KENNEY/retro-fantasy-kit/License.txt" assets/retro/

TOWN="$KENNEY/fantasy-town-kit/Models/GLB format"
copy "$TOWN" town $(cd "$TOWN" && ls *.glb | sed 's/\.glb$//')
cp "$KENNEY/fantasy-town-kit/License.txt" assets/town/

copy "$KENNEY/survival-kit/Models/GLB format" survival \
    tree-log tree-log-small resource-planks resource-wood workbench workbench-grind box box-large bucket tool-axe tool-hammer tool-shovel
cp "$KENNEY/survival-kit/License.txt" assets/survival/

copy "$KENNEY/furniture-kit/Models/GLTF format" furniture chair table bench bookcaseOpenLow
cp "$KENNEY/furniture-kit/License.txt" assets/furniture/

copy "$KENNEY/mini-characters/Models/GLB format" characters \
    character-male-a character-male-c character-female-b character-female-d character-worker
cp "$KENNEY/mini-characters/License.txt" assets/characters/

copy "$AVRAMANIA/Food_Market/glTF" avramania mdvl_food_grain_sack_01 mdvl_food_loaf_01 mdvl_food_produce_crate_01
copy "$AVRAMANIA/Props_Tools_Fencing/glTF" avramania mdvl_props_sack_01 mdvl_props_crate_01 mdvl_props_barrel_01
copy "$AVRAMANIA/Village_Builder/glTF" avramania mdvl_village_well_01
cp "$AVRAMANIA/License.txt" assets/avramania/

mkdir -p assets/textures/retro
cp ../building-generation/assets/textures/retro/*.png assets/textures/retro/
cp ../building-generation/assets/textures/retro/License.txt assets/textures/retro/
