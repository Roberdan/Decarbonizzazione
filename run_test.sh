#!/bin/bash
cd /Users/roberdan/GitHub/Decarbonizzazione-plan-137
cargo test -p decarb-engine --lib parallel 2>&1 > /tmp/test_output.txt
echo "Exit code: $?" >> /tmp/test_output.txt
