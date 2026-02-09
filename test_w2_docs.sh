#!/usr/bin/env bash
set -e

echo "=== Test 1: CHANGELOG.md contains W2 section ==="
if grep -q "W2-Visualization" CHANGELOG.md; then
    echo "✅ CHANGELOG.md has W2-Visualization section"
else
    echo "❌ CHANGELOG.md missing W2-Visualization section"
    exit 1
fi

echo ""
echo "=== Test 2: W2 mentions egui desktop app ==="
if grep -q "egui" CHANGELOG.md; then
    echo "✅ CHANGELOG.md mentions egui"
else
    echo "❌ CHANGELOG.md missing egui mention"
    exit 1
fi

echo ""
echo "=== Test 3: plan-notes.md has W2 learnings ==="
if grep -q "Wave 2 (W2-Visualization)" docs/adr/plan-notes.md; then
    echo "✅ plan-notes.md has W2 section"
else
    echo "❌ plan-notes.md missing W2 section"
    exit 1
fi

echo ""
echo "=== Test 4: ADR for visualization architecture ==="
if grep -q "ADR-" docs/adr/plan-notes.md | grep -i "visualization\|egui\|desktop"; then
    echo "✅ plan-notes.md has visualization ADR"
else
    echo "⚠️  plan-notes.md may be missing visualization ADR (non-critical)"
fi

echo ""
echo "=== Test 5: Metrics/Prometheus mentioned ==="
if grep -q -i "prometheus\|metrics" CHANGELOG.md; then
    echo "✅ CHANGELOG.md mentions metrics/Prometheus"
else
    echo "❌ CHANGELOG.md missing metrics/Prometheus"
    exit 1
fi

echo ""
echo "🎉 All required tests passed!"
