## Summary
<!-- Briefly describe what this PR changes and why. -->

## Related Issue
<!-- Link the relevant GitHub issue, if any. -->

## Verification Checklist
- [ ] `cargo clippy --workspace --all-targets` passes cleanly
- [ ] `cargo test --release -p hw-core -p hw-wmi -p hw-keyboard -p hw-power -p hw-ec` passes
- [ ] Verified discrete GPU (`dGPU`) remains in `D3cold` when idle on battery
- [ ] No new background polling loops or unnecessary allocations added
- [ ] Tested on real Windows 10/11 hardware (specify Lenovo model below)

## Hardware Tested
- **Model:**
- **Windows Version:**
