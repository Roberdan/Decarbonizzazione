#!/usr/bin/env bash
set -euo pipefail

# Convergio Think Tank - Report Compilation Script
# Compiles the LaTeX report to PDF using pdflatex
# Requires: texlive-full or equivalent with pgfplots, tikz, tcolorbox

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TEX_FILE="decarbonizzazione-italia-report.tex"
PDF_FILE="decarbonizzazione-italia-report.pdf"

cd "$SCRIPT_DIR"

echo "=== CTT Report Compiler ==="
echo "Input:  $TEX_FILE"
echo "Output: $PDF_FILE"
echo ""

# Check for pdflatex
if ! command -v pdflatex &>/dev/null; then
	echo "ERROR: pdflatex not found. Install TeX Live:"
	echo "  macOS:  brew install --cask mactex"
	echo "  Linux:  sudo apt install texlive-full"
	exit 1
fi

# Three passes for TOC and cross-references
for pass in 1 2 3; do
	echo "--- Pass $pass/3 ---"
	pdflatex -interaction=nonstopmode -halt-on-error "$TEX_FILE"
done

# Clean auxiliary files
echo ""
echo "--- Cleaning auxiliary files ---"
rm -f *.aux *.log *.out *.toc *.lof *.lot *.fls *.fdb_latexmk *.synctex.gz

echo ""
echo "=== Done ==="
echo "Output: $SCRIPT_DIR/$PDF_FILE"
echo "Pages:  $(pdfinfo "$PDF_FILE" 2>/dev/null | grep Pages | awk '{print $2}' || echo 'unknown')"
