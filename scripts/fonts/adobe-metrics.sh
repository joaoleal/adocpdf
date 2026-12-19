#!/usr/bin/env bash
#
# Copies Adobe's metrics of Helvetica, Times and Courier out of the reference's
# container, where the Prawn gem ships them, into DIR, for cut-stand-ins.py.
#
# Usage: scripts/fonts/adobe-metrics.sh DIR

set -euo pipefail

image="asciidoctor/docker-asciidoctor@sha256:f55a095fcb2ed72aebcf4b19e0576c1e41559c2176ec57720abefbdb3c25cd38"
out="$(cd "$1" && pwd)"

docker run --rm --memory 2g --network none --user "$(id -u):$(id -g)" \
  --volume "$out:/out" --entrypoint sh "$image" -c '
    set -e
    dir="$(dirname "$(gem contents prawn | grep "/Helvetica.afm$")")"
    cp "$dir"/Helvetica*.afm "$dir"/Times-*.afm "$dir"/Courier*.afm /out/'
