#!/usr/bin/env bash
#
# Writes down every theme key Asciidoctor PDF reads.
#
# `adocpdf-theme` reports a key of an author's that is in none of them as not
# known, and publishes the list in `docs/theming.md`. Run this by hand when the
# reference is updated; it needs Docker, which the gate does not.

set -euo pipefail

image="asciidoctor/docker-asciidoctor@sha256:f55a095fcb2ed72aebcf4b19e0576c1e41559c2176ec57720abefbdb3c25cd38"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

docker run --rm --memory 2g --network none --user "$(id -u):$(id -g)" \
  --volume "$root/scripts/reference:/scripts:ro" \
  --volume "$root/crates/adocpdf-theme/reference:/out" \
  --entrypoint ruby "$image" /scripts/keys.rb /out/keys.txt
