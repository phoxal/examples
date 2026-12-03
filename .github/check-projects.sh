#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
studio=${PHOXAL_STUDIO:-phoxal-studio}
command -v "$studio" >/dev/null

cd "$root"
find getting-started hardware-benches motion-and-contact perception robotics \
  \( -name .phoxal -o -name .phoxal-release-library -o -name target \) -prune -o \
  -name project.xml -type f -exec sh -eu -c '
    studio=$1
    shift
    for project do
      "$studio" project validate "$project" >/dev/null
      printf "Validated %s\n" "$project"
    done
  ' sh "$studio" {} +
