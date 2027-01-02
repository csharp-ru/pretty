# Native CLI regression check

Each completed comparison uploads performance.json as performance-<attempt> in GitHub Actions, including when the threshold fails. Inspect the job summary for p50 and nearest-rank p95 in milliseconds. With 11 samples p95 is the maximum. Raw times are seconds.

The native-check-clean-v1 scenario runs the release CLI with --check on 64 clean synthetic files with 300 fields each. Both builds warm up once before 11 alternating pairs on one Linux runner. The median candidate/base ratio must exceed 1.20 and at least nine ratios must exceed 1.10 to fail. A process error fails CI without a valid measurement.

The sha field identifies the tested checkout (the merge commit on PRs). head_sha identifies the source branch tip. base_sha identifies the actual baseline checkout.

This measures a single workload against the baseline. It does not measure installed .NET tool startup, real-world formatting coverage or competitor performance. Artifacts expire according to repository retention.
