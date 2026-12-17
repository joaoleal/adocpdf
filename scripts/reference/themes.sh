#!/usr/bin/env bash
#
# Writes down what Asciidoctor PDF makes of the themes it ships.
#
# `adocpdf-theme` has those theme files and a loader of its own, and a test that
# holds its result against these files. Run this by hand when the themes are
# updated; it needs Docker, which the gate does not.

set -euo pipefail

image="asciidoctor/docker-asciidoctor@sha256:f55a095fcb2ed72aebcf4b19e0576c1e41559c2176ec57720abefbdb3c25cd38"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

docker run --rm --memory 2g --network none --user "$(id -u):$(id -g)" \
  --volume "$root/scripts/reference:/scripts:ro" \
  --volume "$root/crates/adocpdf-theme/reference:/out" \
  --entrypoint ruby "$image" /scripts/themes.rb /out
