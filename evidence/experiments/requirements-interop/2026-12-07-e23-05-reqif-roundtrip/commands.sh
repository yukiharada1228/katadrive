#!/usr/bin/env bash
# E23-05: commands of this run (repository root, source_commit 412df2664ff2f2ea899248de82d5f2b44c7a34fb).
# <venv> and <xsd> are directories outside the repository.
set -eu
uv venv --python 3.12 <venv>
uv pip install --python <venv>/bin/python -r spikes/e23-05-requirements-interop/requirements.in
<venv>/bin/python spikes/e23-05-requirements-interop/scripts/mirror_reqif_xsd.py <xsd>
STRICTDOC=<venv>/bin/strictdoc PYTHON=<venv>/bin/python \
  REQIF_XSD=<xsd>/www.omg.org_spec_ReqIF_20110401_reqif.xsd \
  spikes/e23-05-requirements-interop/scripts/run-poc.sh \
  evidence/experiments/requirements-interop/2026-12-07-e23-05-reqif-roundtrip
