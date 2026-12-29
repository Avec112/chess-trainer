#!/bin/sh
# An Engine for the tests: it answers at once, always the same.
while read -r line; do
  case "$line" in
    uci) echo uciok ;;
    isready) echo readyok ;;
    go*) echo "info depth 1 multipv 1 score cp 30 pv e2e4"; echo "bestmove e2e4" ;;
    quit) exit ;;
  esac
done
