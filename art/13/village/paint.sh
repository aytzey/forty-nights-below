#!/bin/bash
# Paints what is still missing: four people, and Mina's beast in every body and age (its own sheet with her scarf on).
R=/home/aytzey/Documents/Dipkok; A=$R/kontrol/yapim-13/art/village; cd $A
go() { [ -s raw/$1.png ] || $R/kontrol/araclar/boya.sh $A/raw/$1.png $A/prompts/$2.txt "${@:3}" > raw/$1.log 2>&1 & }
for n in edda orrin tamsin bly; do go $n $n $A/ref/$n.png $R/art/raw/lal.png; done
for s in ${AGES:-1}; do for b in fox shell moth boar toad newt; do for k in "" -move; do go cub-$b-$s$k cub-$b $R/art/raw/$b-$s$k.png $A/ref/mina.png; done; done; done
wait; ls -la raw/*.png
