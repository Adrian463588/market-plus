#!/usr/bin/env bash
# Fail if runtime (non-test) code references fixtures or demo markers.
set -u
MAIN_DIRS=("crates" "apps/desktop/src-tauri/src" "apps/desktop/ui/src" "apps/mobile/shared/src/commonMain" "apps/mobile/androidApp/src/main")
PATTERN='recorded_|/fixtures/|sampleBars|mockPrices|FakeProvider|demoSymbols|dummyData|DummyData|MOCK_DATA'
EXCLUDES=(--exclude-dir=test --exclude-dir=androidTest --exclude-dir=commonTest --exclude-dir=jvmTest \
          --exclude-dir=tests --exclude-dir=node_modules --exclude-dir=build --exclude-dir=target \
          --exclude-dir=.git --exclude-dir=docs --exclude-dir=harness --exclude-dir=scripts \
          --exclude='App.test.tsx')
hits=$(grep -rnE "$PATTERN" "${EXCLUDES[@]}" "${MAIN_DIRS[@]}" 2>/dev/null || true)
# Ignore Rust inline #[cfg(test)] lines inside crates/* if any exist beyond line markers; filter test files cleanly
if [ -n "$hits" ]; then
  echo "no-mock-guard: FAIL — fixture/demo markers found in runtime code:"
  echo "$hits"
  exit 1
fi
echo "no-mock-guard: PASS"
