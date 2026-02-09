#!/bin/bash
# Test criteria for T1-doc

set -e

echo "Test 1: CHANGELOG.md exists"
test -f CHANGELOG.md || { echo "FAIL: CHANGELOG.md not found"; exit 1; }
echo "PASS: CHANGELOG.md exists"

echo "Test 2: CHANGELOG.md contains W1 reference"
grep -q 'W1' CHANGELOG.md || { echo "FAIL: W1 not found in CHANGELOG.md"; exit 1; }
echo "PASS: W1 found in CHANGELOG.md"

echo "Test 3: docs/adr/plan-notes.md exists"
test -f docs/adr/plan-notes.md || { echo "FAIL: docs/adr/plan-notes.md not found"; exit 1; }
echo "PASS: docs/adr/plan-notes.md exists"

echo "Test 4: docs/adr/plan-notes.md contains W1 decisions"
grep -q 'W1' docs/adr/plan-notes.md || { echo "FAIL: W1 not found in plan-notes.md"; exit 1; }
echo "PASS: W1 found in plan-notes.md"

echo ""
echo "All tests passed!"
