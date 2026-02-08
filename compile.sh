#!/bin/bash
set -euo pipefail

# Compile LaTeX report to PDF
# Usage: ./compile.sh

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TEX_FILE="report-decarbonizzazione-italia.tex"
PDF_FILE="report-decarbonizzazione-italia.pdf"

cd "$SCRIPT_DIR"

echo "Compiling ${TEX_FILE}..."

# Run pdflatex twice for cross-references and TOC
pdflatex -interaction=nonstopmode "${TEX_FILE}" >/dev/null 2>&1 || true
pdflatex -interaction=nonstopmode "${TEX_FILE}" >/dev/null 2>&1 || true

if [ -f "${PDF_FILE}" ]; then
	echo "PDF generated: ${SCRIPT_DIR}/${PDF_FILE}"
	ls -lh "${PDF_FILE}"
else
	echo "ERROR: PDF generation failed."
	echo "Running pdflatex with full output for debugging:"
	pdflatex -interaction=nonstopmode "${TEX_FILE}"
	exit 1
fi

# Clean auxiliary files
rm -f *.aux *.log *.out *.toc *.fls *.fdb_latexmk *.synctex.gz 2>/dev/null || true

echo "Done. Auxiliary files cleaned."
