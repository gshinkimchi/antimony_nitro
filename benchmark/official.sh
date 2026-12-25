#!/bin/bash
# Runs Antimony's own benchmark, src/test/runtime_evaluation/evaluation.py, unmodified.
# official.sh OUTDIR PYTHON [PYTHONPATH]
set -e
here=$(cd "$(dirname "$0")/.." && pwd)
src=$here/src/test/runtime_evaluation
mkdir -p "$1"; cd "$1"; rm -f evaluation_results.csv; ln -sfn "$src/large_biomodels" large_biomodels
MPLBACKEND=Agg PYTHONPATH=$3 "$2" "$src/evaluation.py"
"$2" - <<'P'
import pandas as pd
d = pd.read_csv('evaluation_results.csv')
print(d.groupby('biomodel_id')[['file_size', 'sbml_to_antimony_s', 'antimony_to_sbml_s']].mean().to_string())
print('sum of means', d.groupby('biomodel_id')[['sbml_to_antimony_s', 'antimony_to_sbml_s']].mean().sum().to_dict())
P
