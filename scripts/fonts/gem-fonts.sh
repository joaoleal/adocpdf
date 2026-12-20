#!/usr/bin/env bash
#
# Copies the fonts Asciidoctor PDF ships out of the reference's container
# into DIR, for rescale-like-prawn.py, which checks each against the SHA-256
# it pins.
#
# Usage: scripts/fonts/gem-fonts.sh DIR

set -euo pipefail

image="asciidoctor/docker-asciidoctor@sha256:f55a095fcb2ed72aebcf4b19e0576c1e41559c2176ec57720abefbdb3c25cd38"
out="$(cd "$1" && pwd)"

docker run --rm --memory 2g --network none --user "$(id -u):$(id -g)" \
  --volume "$out:/out" --entrypoint sh "$image" -c '
    set -e
    dir="$(dirname "$(gem contents asciidoctor-pdf | grep "/data/fonts/notoserif-regular-subset.ttf$")")"
    cp "$dir"/*.ttf /out/'
