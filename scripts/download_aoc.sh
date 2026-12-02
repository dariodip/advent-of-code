#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: $0 <year> <day|start_day,end_day> [output_dir]"
    echo "  output_dir defaults to src/year<year>"
    echo "  Requires AOC_SESSION to be exported (the Advent of Code session cookie)."
    echo "Example: $0 2026 1"
    echo "Example: $0 2026 1,3"
    exit "${1:-1}"
}

if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ]; then
    usage 0
fi

if [ $# -lt 2 ]; then
    usage 1
fi

year=$1
days=$2
output_dir=${3:-"src/year$year"}

if [ -z "${AOC_SESSION:-}" ]; then
    echo "AOC_SESSION is not set. Export your Advent of Code session cookie first." >&2
    exit 1
fi

mkdir -p "$output_dir"

IFS=',' read -r -a day_list <<< "$days"
for day in "${day_list[@]}"; do
    padded=$(printf '%02d' "$day")
    output="$output_dir/day${padded}_input.txt"
    echo "Downloading $year day $day -> $output"
    curl -sSf -H "Cookie: session=$AOC_SESSION" \
        -o "$output" \
        "https://adventofcode.com/$year/day/$day/input"
    sleep 1
done
