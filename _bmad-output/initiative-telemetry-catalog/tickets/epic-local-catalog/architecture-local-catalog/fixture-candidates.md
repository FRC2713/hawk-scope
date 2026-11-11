# Existing recording fixture candidates

Superseding user direction: trust wpilog-polars and hoot-polars outputs. Official-tool comparisons are not required. Hawk Scope validates its integration and preservation of the selected libraries outputs; see fixture-inspection.md.

Inspected 2026-11-11. Prefer existing paired WPILog/Hoot recordings per user direction. Files remain external and untouched; do not commit raw logs. These are inventory candidates, not validated decoding or grouping oracles.

Desktop/Downloads inventory found 3,130 WPILog files, 487 Hoot files, and 33 directories containing both formats. Copies may be duplicated; counts are not unique recordings.

- Q5: compact opening paired candidate (about 67 MiB), one WPILog and two apparent bus Hoot files. Use its WPILog for the first slice and its Hoot files for story 2.3. It is a competition candidate; retain a separate practice fixture for the practice-session check.
- Q48: two apparent timestamp groups, each with two Hoot files and a WPILog; useful to investigate repeated-run boundaries. Do not label as replay or infer grouping solely from the directory.

## Candidate file identities

| Relative path under Downloads/2713_logs/Competition/MAREA | Bytes | SHA-256 |
| --- | ---: | --- |
| Q5/akit_26-03-14_16-24-15_marea_q5.wpilog | 39403520 | 9eff30091ad4cdd82b72418699fc4de95541a1dc8dd6e37f9ae81b0a4e08ab10 |
| Q5/MAREA_Q5_5534B49C46324B532020204A1D0B12FF_2026-03-14_16-24-12.hoot | 27459584 | a5bac1cf9cc44673ac941dc0ebc700b366ab3cd04d01e618b47f21d7cda31403 |
| Q5/MAREA_Q5_rio_2026-03-14_16-24-12.hoot | 3358720 | 3c72deafc89b43afccefd32a06c691312f22e280b116239d9952f198a326f3b1 |
| Q48/akit_26-03-15_00-12-14_marea_q48.wpilog | 49512448 | 7847e9f1ed1f5376b0291b39af5746ed9d2b66ced58cd3efb999b84e4f6b5bcc |
| Q48/akit_26-03-15_00-20-15_marea_q48.wpilog | 1507328 | 68ae2814f17eb00c2dc14a2ea0be387c1cf8c4722786fe3de7b9ccd1254f4bc2 |
| Q48/MAREA_Q48_5534B49C46324B532020204A1D0B12FF_2026-03-15_00-12-10.hoot | 31309824 | 46aa9487ee16f7ea0efa61682bd1a9da092013bbdeb031ca00675ac638d32682 |
| Q48/MAREA_Q48_5534B49C46324B532020204A1D0B12FF_2026-03-15_00-19-51.hoot | 4849664 | 70356875282a6415adc94bd0bcdd32b344b76b61f69cbcf1489b89039f2cdee6 |
| Q48/MAREA_Q48_rio_2026-03-15_00-12-10.hoot | 1605632 | 5e5ab7568333509c5952d82bb61fe5cd6eeb9e20887f7780e80f35125f575ed7 |
| Q48/MAREA_Q48_rio_2026-03-15_00-19-51.hoot | 81920 | 09b8244865dd4b74f46badcf666cfe6858e4d946b67f313dd3a787e39b77e7a4 |

## Remaining fixture work

Validate headers/decoder compatibility and expected raw values; establish robot/season, clocks, entry types and grouping from contents. Add a real practice fixture and verify standalone Hoot intake from an isolated test copy. Synthetic narrow fixtures may supplement real recordings for exact edge-case assertions. No new recording or REV fixture is required.

## Inspection results

See [fixture inspection](fixture-inspection.md) for decoded observations, exact-value assertions, practice evidence and the resolved Hoot assembly differences and observation-preservation contract.
