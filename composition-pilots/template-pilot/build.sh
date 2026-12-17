#!/bin/sh
set -eu
clang++ -std=c++17 -O3 -ffp-contract=off search.cpp -o search
{ sed '/^int main(/,$d' search.cpp; cat layout.cpp; } |
  clang++ -std=c++17 -O3 -ffp-contract=off -x c++ - -o layout
