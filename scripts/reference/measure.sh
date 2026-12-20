#!/usr/bin/env bash
#
# Writes down where Asciidoctor PDF puts everything in the documents of the
# reference corpus.
#
# `crates/adocpdf-cli/tests/reference.rs` lays the same documents out and holds
# every place, size, typeface and colour against these files. Run this by hand
# when the corpus changes; it needs Docker, which the gate does not.

set -euo pipefail

image="asciidoctor/docker-asciidoctor@sha256:f55a095fcb2ed72aebcf4b19e0576c1e41559c2176ec57720abefbdb3c25cd38"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

docker run --rm --memory 2g --network none --user "$(id -u):$(id -g)" \
  --volume "$root/scripts/reference:/scripts:ro" \
  --volume "$root/crates/adocpdf-cli/tests/reference:/corpus" \
  --tmpfs /work:mode=1777 --workdir /work \
  --entrypoint sh "$image" -c '
    set -e
    mkdir -p /corpus/measured
    for source in /corpus/*.adoc; do
      name="$(basename "$source" .adoc)"
      asciidoctor-pdf --attribute reproducible --out-file "/work/$name.pdf" "$source"
      ruby /scripts/measure.rb "/work/$name.pdf" > "/corpus/measured/$name.txt"
    done'
