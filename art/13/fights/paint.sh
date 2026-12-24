#!/bin/bash
# paints everything of this folder that isn't painted yet; the references are named here
R=/home/aytzey/Documents/Dipkok; B=$R/kontrol/araclar/boya.sh; cd $R/kontrol/yapim-13/art/fights; A=$R/kontrol/yapim-13/labs/fights/assets; L=$R/kontrol/yapim-11/art-lab/raw
go() { n=$1; shift; [ -e raw/$n.png ] || $B $PWD/raw/$n.png $PWD/prompts/$n.txt "$@" >raw/$n.log 2>&1; }
for s in wind herd edge sleeper packs burrow duel; do go scene-$s $A/icons/goal-elder.png $A/icons/goal-flight.png & done
go pits $L/guide-flat.png $L/flat-brink.png $A/kit/frost-plate.png $A/kit/grotto-plate.png &
go burrow $L/target-a.png $A/icons/goal-elder.png &
wait
go sleeper $A/units/shell-3.png raw/scene-sleeper.png &
go herd $A/units/boar-3.png raw/scene-herd.png &
wait; ls raw
