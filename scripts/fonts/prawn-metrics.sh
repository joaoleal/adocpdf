#!/usr/bin/env bash
#
# Writes how Prawn measures each font Asciidoctor PDF ships, by Prawn's own
# code in the reference's container, to
# crates/adocpdf-theme/reference/prawn-metrics/<font>.txt, which the tests
# hold the shipped fonts to. See prawn-metrics.rb for what is written.
#
# Usage: scripts/fonts/prawn-metrics.sh

set -euo pipefail

image="asciidoctor/docker-asciidoctor@sha256:f55a095fcb2ed72aebcf4b19e0576c1e41559c2176ec57720abefbdb3c25cd38"
here="$(cd "$(dirname "$0")" && pwd)"
out="$here/../../crates/adocpdf-theme/reference/prawn-metrics"
mkdir -p "$out"

docker run --rm --memory 2g --network none --user "$(id -u):$(id -g)" \
  --volume "$here:/scripts:ro" --volume "$(cd "$out" && pwd):/out" \
  --entrypoint sh "$image" -c '
    set -e
    dir="$(dirname "$(gem contents asciidoctor-pdf | grep "/data/fonts/notoserif-regular-subset.ttf$")")"
    for font in "$dir"/*.ttf; do
      ruby /scripts/prawn-metrics.rb "$font" > "/out/$(basename "$font" .ttf).txt"
    done'
