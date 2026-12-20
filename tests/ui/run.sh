#!/usr/bin/env bash
# Headless UI tests. Needs Node 18+ and:  npm install jsdom   (in this folder or anywhere on NODE_PATH)
cd "$(dirname "$0")" && for t in chrome pages sidebar; do node $t.test.js || exit 1; done
