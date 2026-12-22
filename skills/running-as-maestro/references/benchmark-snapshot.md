# Model benchmark snapshot

Generated supporting evidence for maestro model/effort selection. Compare only
within a source and version; task-specific judgment and the current roster remain
authoritative. `★` marks the point-estimate cost/performance Pareto frontier.

- Retrieved after semantic change: `2026-12-22T16:43:44Z`
- Parser version: `6`
- Normalized SHA-256: `67bb87fcc8c4f8ff629a9c8992d64f4c96664cb3adf16d11c574d11905fa67a8`
- Scores and costs are source-reported; no composite or cross-source ranking is calculated.

## DeepSWE

Source: [DeepSWE](https://deepswe.datacurve.ai/) · version `1.1` · source updated `2026-09-22T06:27:15Z` · tasks `113` · normalized SHA-256 `805f99dc7170a64143cc6145e7b437e6e212caf9cd9b0a2e3d47f144728e6b34`

Metric: `pass@1` · Autonomous software-engineering rollouts; score is attempt pass@1. Confidence intervals are run-to-run estimates; provider, verifier, and network errors are excluded.

Shared harness: `mini-swe-agent` · configuration is derived from model + effort.

| model | effort | score | avg cost/task | uncertainty / sample | Pareto |
| --- | --- | ---: | ---: | --- | :---: |
| gpt-6-astra | xhigh | 74.12% | $4.429 | 95% CI 71.25–76.98%; n=452; runs=4 | ★ |
| gemini-3-8-flash | high | 73.83% | $2.362 | 95% CI 72.41–75.24%; n=447; runs=4 | ★ |
| claude-opus-5 | max | 73.65% | $11.838 | 95% CI 69.78–77.52%; n=444; runs=4 |  |
| gpt-6-astra | high | 73.23% | $3.924 | 95% CI 69.81–76.65%; n=452; runs=4 |  |
| gpt-6-astra | max | 73.23% | $7.498 | 95% CI 72.40–74.06%; n=452; runs=4 |  |
| claude-opus-5 | xhigh | 73.15% | $9.072 | 95% CI 70.09–76.22%; n=447; runs=4 |  |
| claude-opus-5 | high | 72.83% | $6.076 | 95% CI 70.88–74.77%; n=449; runs=4 |  |
| gpt-6-astra | medium | 72.79% | $3.075 | 95% CI 70.20–75.38%; n=452; runs=4 |  |
| gpt-5-6-sol | max | 72.67% | $8.386 | 95% CI 69.84–75.50%; n=450; runs=4 |  |
| gemini-3-8-flash | medium | 71.02% | $1.967 | 95% CI 68.74–73.30%; n=452; runs=4 | ★ |
| gpt-5-6-sol | xhigh | 70.73% | $4.704 | 95% CI 69.91–71.55%; n=451; runs=4 |  |
| claude-fable-5 | xhigh | 69.91% | $13.415 | 95% CI 66.67–73.16%; n=452; runs=4 |  |
| claude-fable-5 | max | 69.72% | $21.635 | 95% CI 65.69–73.76%; n=436; runs=4 |  |
| gpt-5-6-terra | max | 69.62% | $4.946 | 95% CI 67.07–72.18%; n=451; runs=4 |  |
| gpt-5-6-sol | high | 69.40% | $3.470 | 95% CI 67.97–70.83%; n=451; runs=4 |  |
| glm-5-3 | max | 68.96% | $3.993 | 95% CI 65.94–71.98%; n=451; runs=4 |  |
| claude-opus-5 | medium | 68.90% | $3.290 | 95% CI 67.73–70.08%; n=447; runs=4 |  |
| claude-fable-5 | high | 68.60% | $9.178 | 95% CI 67.48–69.73%; n=430; runs=4 |  |
| kimi-k3 | max | 68.51% | $4.655 | 95% CI 63.98–73.05%; n=451; runs=4 |  |
| grok-4-6 | medium | 67.48% | $3.449 | 95% CI 65.20–69.76%; n=452; runs=4 |  |
| gpt-5-6-luna | max | 67.19% | $3.028 | 95% CI 63.20–71.18%; n=448; runs=4 |  |
| gpt-6-astra | low | 67.04% | $1.595 | 95% CI 65.73–68.34%; n=452; runs=4 | ★ |
| gpt-5-5 | xhigh | 67.04% | $7.226 | 95% CI 60.57–73.50%; n=452; runs=4 |  |
| grok-4-6 | xhigh | 66.74% | $5.498 | 95% CI 64.56–68.92%; n=451; runs=4 |  |
| gemini-3-7-flash | medium | 65.49% | $2.025 | 95% CI 62.40–68.57%; n=452; runs=4 |  |
| claude-fable-5 | medium | 65.37% | $6.088 | 95% CI 60.95–69.79%; n=436; runs=4 |  |
| gemini-3-7-flash | high | 65.27% | $2.176 | 95% CI 63.48–67.05%; n=452; runs=4 |  |
| grok-4-6 | high | 65.19% | $4.385 | 95% CI 63.65–66.72%; n=451; runs=4 |  |
| gpt-5-5 | high | 64.38% | $5.100 | 95% CI 61.26–67.50%; n=452; runs=4 |  |
| glm-5-3-flash | max | 63.39% | $0.482 | 95% CI 59.01–67.77%; n=448; runs=4 | ★ |
| deepseek-v4-pro | max | 62.83% | $0.241 | 95% CI 56.50–69.17%; n=452; runs=4 | ★ |
| gpt-5-6-sol | medium | 61.06% | $1.862 | 95% CI 59.48–62.65%; n=452; runs=4 |  |
| gpt-5-6-terra | xhigh | 60.18% | $2.127 | 95% CI 58.05–62.30%; n=452; runs=4 |  |
| claude-fable-5 | low | 59.58% | $3.758 | 95% CI 56.79–62.38%; n=433; runs=4 |  |
| claude-opus-4-8 | max | 58.97% | $13.223 | 95% CI 57.21–60.74%; n=429; runs=4 |  |
| claude-opus-5 | low | 58.13% | $1.663 | 95% CI 55.80–60.46%; n=449; runs=4 |  |
| qwen3-8-max | xhigh | 57.46% | $3.729 | 95% CI 54.80–60.12%; n=449; runs=4 |  |
| gpt-5-6-luna | xhigh | 56.86% | $1.536 | 95% CI 54.69–59.03%; n=452; runs=4 |  |
| muse-spark-1-2 | xhigh | 54.87% | $3.696 | 95% CI 52.74–56.99%; n=452; runs=4 |  |
| claude-opus-4-8 | xhigh | 54.36% | $8.006 | 95% CI 50.65–58.08%; n=447; runs=4 |  |
| gpt-5-5 | medium | 53.98% | $2.749 | 95% CI 51.43–56.54%; n=452; runs=4 |  |
| claude-sonnet-5 | max | 53.85% | $26.400 | 95% CI 49.61–58.08%; n=442; runs=4 |  |
| gpt-5-6-terra | high | 53.76% | $1.134 | 95% CI 49.43–58.09%; n=452; runs=4 |  |
| gemini-3-7-flash | low | 53.76% | $1.832 | 95% CI 51.17–56.35%; n=452; runs=4 |  |
| grok-4-5 | high | 53.76% | $2.416 | 95% CI 51.48–56.04%; n=452; runs=4 |  |
| deepseek-v4-flash | max | 53.32% | $0.100 | 95% CI 49.75–56.89%; n=452; runs=4 | ★ |
| muse-spark-1-1 | xhigh | 53.32% | $2.361 | 95% CI 50.28–56.35%; n=452; runs=4 |  |
| claude-opus-4-8 | high | 51.77% | $4.282 | 95% CI 47.21–56.33%; n=452; runs=4 |  |
| gpt-5-4 | xhigh | 51.77% | $5.652 | 95% CI 50.27–53.27%; n=452; runs=4 |  |
| claude-sonnet-5 | xhigh | 49.67% | $11.891 | 95% CI 46.21–53.12%; n=451; runs=4 |  |
| claude-opus-4-8 | medium | 48.67% | $3.444 | 95% CI 46.43–50.91%; n=452; runs=4 |  |
| claude-sonnet-5 | high | 48.23% | $7.426 | 95% CI 43.72–52.74%; n=452; runs=4 |  |
| gemini-3-6-flash | high | 46.68% | $4.419 | 95% CI 42.98–50.39%; n=452; runs=4 |  |
| gpt-5-6-sol | low | 45.35% | $1.074 | 95% CI 42.97–47.74%; n=452; runs=4 |  |
| gpt-5-6-luna | high | 44.25% | $0.778 | 95% CI 41.33–47.17%; n=452; runs=4 |  |
| glm-5-2 | max | 43.78% | $3.920 | 95% CI 42.05–45.50%; n=450; runs=4 |  |
| grok-4-6 | low | 41.65% | $1.042 | 95% CI 39.33–43.97%; n=449; runs=4 |  |
| claude-opus-4-8 | low | 40.80% | $2.293 | 95% CI 39.33–42.26%; n=451; runs=4 |  |
| claude-sonnet-5 | medium | 39.78% | $4.079 | 95% CI 36.65–42.91%; n=450; runs=4 |  |
| glm-5-2 | high | 36.28% | $2.836 | 95% CI 31.53–41.03%; n=452; runs=4 |  |
| gemini-3-5-flash | high | 36.06% | $3.447 | 95% CI 32.10–40.03%; n=452; runs=4 |  |
| gpt-5-6-terra | medium | 35.11% | $0.583 | 95% CI 31.73–38.49%; n=450; runs=4 |  |
| kimi-k2-7-code | default | 30.53% | $2.816 | 95% CI 30.03–31.03%; n=452; runs=4 |  |
| claude-sonnet-5 | low | 30.51% | $2.187 | 95% CI 29.39–31.64%; n=449; runs=4 |  |
| claude-sonnet-4-6 | high | 29.93% | $5.522 | 95% CI 25.84–34.03%; n=451; runs=4 |  |
| gpt-5-5 | low | 26.99% | $1.200 | 95% CI 24.70–29.29%; n=452; runs=4 |  |
| gpt-5-6-terra | low | 24.05% | $0.428 | 95% CI 23.28–24.83%; n=449; runs=4 |  |
| gemini-3-1-pro-preview | high | 11.73% | $2.143 | 95% CI 10.24–13.21%; n=452; runs=4 |  |
| gpt-5-6-luna | medium | 11.28% | $0.216 | 95% CI 10.45–12.11%; n=452; runs=4 |  |
| gpt-5-6-luna | low | 1.55% | $0.072 | 95% CI 0.72–2.38%; n=452; runs=4 | ★ |

## CursorBench

Source: [CursorBench](https://cursor.com/cursorbench) · version `4.1` · source updated `2026-11-18` · normalized SHA-256 `cc69773b8a91fffae2393f867beb1b4471c3807a6c88f169665b5fd1e26ad48a`

Metric: `score` · Ambiguous, multi-file tasks from real Cursor sessions. No uncertainty or sample count is published; small score differences may not be meaningful.

Shared harness/config: `Cursor benchmark agent` · `published CursorBench configuration`.

| model | effort | score | avg cost/task | uncertainty / sample | Pareto |
| --- | --- | ---: | ---: | --- | :---: |
| GPT-6.3 Astra | Max | 67.70% | $11.360 | — | ★ |
| Gemini Neon | Extra High | 65.40% | $10.670 | — | ★ |
| GPT-6.2 Astra | Max | 65.20% | $8.120 | — | ★ |
| GPT-6.3 Astra | Extra High | 64.40% | $6.490 | — | ★ |
| Opus 5.6 | Max | 63.90% | $15.620 | — |  |
| Gemini Neon | High | 63.70% | $6.540 | — |  |
| GPT-6.2 Astra | Extra High | 63.10% | $6.440 | — | ★ |
| GPT-6.2 Astra | High | 62.80% | $5.360 | — | ★ |
| GPT-6.3 Astra | High | 62.10% | $4.270 | — | ★ |
| Gemini Carbon | High | 61.50% | $8.520 | — |  |
| Gemini Hydrogen | Extra High | 61.40% | $8.090 | — |  |
| Fable 5.2 | Max | 61.30% | $48.110 | — |  |
| Opus 5.6 | High | 61.00% | $3.250 | — | ★ |
| Opus 5.6 | Extra High | 60.90% | $4.620 | — |  |
| Gemini Carbon | Medium | 60.40% | $7.220 | — |  |
| Opus 5.6 | Low | 58.90% | $2.270 | — | ★ |
| Sonnet 5.6 | Max | 58.90% | $6.240 | — |  |
| GPT-6.2 Astra | Medium | 58.80% | $3.170 | — |  |
| Fable 5.2 | Extra High | 58.80% | $17.840 | — |  |
| Opus 5.6 | Medium | 58.60% | $2.560 | — |  |
| Opus 5.5 | Max | 58.10% | $11.880 | — |  |
| Gemini Neon | Medium | 57.70% | $3.070 | — |  |
| Gemini Helium | Extra High | 57.40% | $2.010 | — | ★ |
| GPT-6.2 Sol | Max | 57.30% | $1.670 | — | ★ |
| Gemini Hydrogen | High | 57.30% | $4.570 | — |  |
| Sonnet 5.6 | Extra High | 57.00% | $2.570 | — |  |
| Opus 5.5 | Extra High | 56.70% | $6.540 | — |  |
| GPT-6.3 Astra | Medium | 56.50% | $1.860 | — |  |
| Gemini Argon | High | 56.50% | $9.140 | — |  |
| Fable 5.2 | High | 56.50% | $10.510 | — |  |
| Gemini Argon | Medium | 55.80% | $7.640 | — |  |
| Gemini Carbon | Low | 55.00% | $8.640 | — |  |
| Gemini Helium | High | 54.70% | $2.040 | — |  |
| GPT-6.1 Terra | Max | 54.60% | $1.560 | — | ★ |
| Opus 5.5 | High | 54.50% | $3.870 | — |  |
| Sonnet 5.5 | Max | 54.40% | $8.630 | — |  |
| Fable 5.2 | Medium | 54.20% | $5.010 | — |  |
| GPT-6.2 Sol | Extra High | 53.80% | $1.230 | — | ★ |
| Sonnet 5.6 | High | 53.70% | $1.570 | — |  |
| Fable 5.2 | Low | 53.40% | $4.260 | — |  |
| GPT-6.2 Sol | High | 53.00% | $1.060 | — | ★ |
| Sonnet 5.6 | Medium | 51.10% | $0.920 | — | ★ |
| GPT-6.2 Sol | Medium | 50.50% | $0.790 | — | ★ |
| Opus 5.5 | Medium | 50.00% | $2.850 | — |  |
| Sonnet 5.5 | Extra High | 49.90% | $3.130 | — |  |
| GPT-6.1 Terra | Extra High | 49.40% | $0.780 | — | ★ |
| Grok 4.7 | Extra High | 48.60% | $10.190 | — |  |
| Sonnet 5.6 | Low | 48.50% | $0.720 | — | ★ |
| Haiku 5.5 | Max | 48.40% | $1.140 | — |  |
| Gemini Argon | Low | 47.90% | $7.960 | — |  |
| Muse Ember 1.1 | Max | 47.10% | $0.060 | — | ★ |
| GPT-6.1 Terra | High | 46.70% | $0.550 | — |  |
| Amazon Ergo | default | 46.60% | $1.570 | — |  |
| Gemini Hydrogen | Medium | 46.40% | $1.280 | — |  |
| Muse Ember 1.1 | Extra High | 46.20% | $0.050 | — | ★ |
| Grok 4.7 | High | 46.00% | $6.880 | — |  |
| Muse Ember 1.1 | High | 45.80% | $0.040 | — | ★ |
| GPT-6.2 Astra | Low | 45.70% | $1.570 | — |  |
| Gemini Neon | Low | 45.50% | $1.260 | — |  |
| Gemini Helium | Medium | 45.30% | $0.780 | — |  |
| Haiku 5.5 | Extra High | 45.20% | $0.560 | — |  |
| GPT-6.1 Sol | Max | 45.20% | $1.130 | — |  |
| GPT-6.3 Astra | Low | 44.50% | $0.710 | — |  |
| Grok 4.6 | Extra High | 44.30% | $5.260 | — |  |
| Sonnet 5.5 | High | 43.80% | $1.410 | — |  |
| GPT-6.1 Terra | Medium | 43.60% | $0.370 | — |  |
| Opus 5.5 | Low | 42.70% | $1.430 | — |  |
| Muse Ember 1.1 | Medium | 42.50% | $0.030 | — | ★ |
| Grok 4.7 | Medium | 42.50% | $5.520 | — |  |
| GPT-6.1 Sol | Extra High | 42.10% | $0.860 | — |  |
| Muse Spark 1.3 | Max | 41.90% | $2.890 | — |  |
| GPT-6.1 Sol | High | 41.60% | $0.820 | — |  |
| GPT-6.1 Sol | Medium | 41.40% | $0.690 | — |  |
| Grok 4.6 | High | 41.30% | $4.280 | — |  |
| GPT-5.6 Sol | Max | 40.90% | $7.600 | — |  |
| Grok 4.6 | Medium | 38.90% | $2.590 | — |  |
| Muse Ember 1.1 | Low | 38.60% | $0.020 | — | ★ |
| GPT-6.2 Sol | Low | 38.40% | $0.360 | — |  |
| Haiku 5.5 | High | 37.50% | $0.310 | — |  |
| GPT-5.6 Sol | Extra High | 37.40% | $4.320 | — |  |
| GPT-6.1 Sol | Low | 36.70% | $0.430 | — |  |
| GPT-6.1 Terra | Low | 34.90% | $0.170 | — |  |
| Muse Spark 1.3 | Extra High | 34.60% | $2.330 | — |  |
| Sonnet 5.5 | Medium | 34.30% | $0.630 | — |  |
| Haiku 5.5 | Medium | 34.20% | $0.170 | — |  |
| GPT-5.6 Sol | High | 33.20% | $3.000 | — |  |
| Grok 4.6 | Low | 33.10% | $1.760 | — |  |
| GPT-6 Luna | Max | 32.80% | $0.150 | — |  |
| GPT-6.1 Terra None | default | 32.50% | $0.390 | — |  |
| Muse Spark 1.3 | High | 32.10% | $1.970 | — |  |
| Sonnet 5.5 | Low | 31.80% | $0.440 | — |  |
| Grok 4.7 | Low | 31.50% | $2.730 | — |  |
| Muse Spark 1.3 | Medium | 31.30% | $1.750 | — |  |
| GPT-6 Luna | Extra High | 31.00% | $0.110 | — |  |
| Gemini Helium | Low | 29.00% | $0.210 | — |  |
| GPT-6 Luna | High | 28.90% | $0.100 | — |  |
| GPT-5.6 Sol | Medium | 28.70% | $1.970 | — |  |
| Haiku 5.5 | Low | 27.80% | $0.080 | — |  |
| Muse Spark 1.3 | Low | 27.50% | $1.130 | — |  |
| GPT-6 Luna | Medium | 25.50% | $0.070 | — |  |
| Gemini Helium | Minimal | 25.40% | $0.170 | — |  |
| Gemini Hydrogen | Low | 23.90% | $0.280 | — |  |
| GPT-5.6 Sol | Low | 23.00% | $0.980 | — |  |
| Muse Spark 1.3 | Minimal | 21.30% | $0.690 | — |  |
| GPT-6 Luna | Low | 15.60% | $0.020 | — |  |
| GPT-6 Luna None | default | 12.10% | $0.100 | — |  |
