# Fixture inspection and expected results

## Decoder trust boundary (superseding user decision)

Trust wpilog-polars and hoot-polars outputs. Decoder correctness belongs to those libraries and their own tests. Hawk Scope tests must verify preservation, storage, source identity, query results and presentation against the selected library build's output. No official-tool exports or independent decoder-validation exercise is required.

Record the actual library versions used. Existing standalone hoot-polars results are usable evidence for that identified build; the separate Python-reader observations and old bigdata transformations remain exploratory. Compare against wpilog-polars when implementing WPILog ingestion. Different physical row layouts do not themselves indicate a decoder defect. Investigate only differences introduced by Hawk Scope or failures that prevent its integration from working.

Inspected 2026-11-11. Originals were read without alteration. Generated Parquet and the old importer library live in a fresh temporary directory recorded in fixture-run-path.txt. This does not adopt the old importer, automatic alignment or sparse row layout.

## WPILog fixtures

Counts are complete data records from the existing WPILib Python reader, excluding controls, not required physical SQL row counts. [Detailed observations](fixture-evidence/wpilog-observations.json) include source hashes, per-entry counts, types, exact first/last payloads and sequence positions.

| File | Data observations | Declared entries | Min timestamp (us) | Max timestamp (us) | Unconsumed bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Q5, 16-24-15 | 1,228,819 | 606 | 3,550,273 | 316,467,440 | 8 |
| Q48, 00-12-14 | 1,268,204 | 621 | 3,181,390 | 325,778,930 | 10 |
| Q48, 00-20-15 | 27,643 | 581 | 2,393,173 | 77,807,771 | 73 |
| Practices/2024-W38/Log_24-09-18_14-06-58.wpilog | 7,529,124 | 403 | 1,951,385 | 2,547,620,882 | 0 |

All four have zero unknown-entry data records and zero backwards adjacent data timestamps. Many observations share timestamps; preserve them. Unconsumed bytes identify the reader's stopping position, not proof of a clean shutdown or an exact tail classification. No file-stability wait is needed.

### First-slice integration assertion candidates

- Q5 identifies team 2713, eventually event MAREA and match 5. Initial empty/zero metadata must not override later recorded match identity.
- `/SystemStats/TeamNumber`: one int64 observation, value 2713 at 3550273 us, zero-based data-record sequence 37, payload `990a000000000000`.
- `/DriverStation/MatchNumber`: four observations; last value 5 at 113868514 us, sequence 268202.
- `/DriverStation/EventName`: four observations; last value MAREA at 113848016 us, sequence 268159.
- Q5 contains scalar, array, raw, JSON, struct and struct-schema entries. Preserve declared types and payloads. This inspection does not establish generic struct decoding; custom-type handling must not silently omit or coerce values.
- The practice fixture identifies team 2713, with match number zero and empty event name throughout (one observation each). Create one practice session under the selected season/configuration identity. Filename year does not automatically assign a robot.
- Restart must reproduce observations and identities through desktop and CLI. A renamed copy under the same robot skips without adding observations.
- Q48 has two distinct WPILog sources that both eventually name MAREA match 48. The later file records Enabled=false once. Do not label it a replay or successful match from its filename alone.

## Hoot evidence

All six selected files decode standalone with the existing hoot-polars binary in lenient-tail mode, without WPILog. All report recovered incomplete tails and unsupported physical record categories. Preserve originals and surface decoder limitations; supported-signal success does not mean every CAN record is understood.

| File group | Bus | Signals with updates | Semantic updates | Decoder sparse timestamps |
| --- | --- | ---: | ---: | ---: |
| Q5 | canivore | 1,797 | 34,470,490 | 779,870 |
| Q5 | rio | 229 | 1,271,010 | 142,463 |
| Q48 00-12-10 | canivore | 1,797 | 37,127,859 | 840,343 |
| Q48 00-12-10 | rio | 229 | 544,234 | 79,662 |
| Q48 00-19-51 | canivore | 1,797 | 7,740,243 | 175,028 |
| Q48 00-19-51 | rio | 5 | 6,551 | 6,551 |

Q5 bus headers share start time 1773505450 Unix seconds and identify distinct buses. Q48 has two paired header starts, 1773533528 and 1772296966. The latter disagrees with its March filename date. Preserve distinct sources and uncertain provenance; do not infer alignment or native run identity solely from these flattened directories.

Projected Q5 RobotEnable conversion produced 6,874 rio and 6,881 canivore observations. Both begin false at 446466 us and transition true at 153170966 us, false at 173485606 us and true at 177477227 us. Full transitions are in [q5-hoot-enable.json](fixture-evidence/q5-hoot-enable.json). These are decoder-specific observations, not an adopted resampling rule.

## Hoot repository handoff (2026-11-11)

The user-provided Hoot repository investigation resolves the physical row-count gap as wide versus device-grouped assembly. Standalone exports and both fresh and historical bigdata imports match per signal when compared using raw timestamps. This establishes adapter behavior, not a newly demonstrated decoding bug; old bigdata transformations remain historical evidence, not Hawk Scope's acceptance oracle.

In the investigated rio sparse exports, existing last-update-wins behavior collapses 50,131 observations, including six changed-value overwrites. Canivore preserves all supported observations in the investigated data. These findings are fixture-specific, not a completeness guarantee for all Hoot recordings. Sparse export rows must not serve as an observation-preserving baseline.

For story 2.3, use the selected hoot-polars build's `HootReader::updates` plus schema as the observation-preservation contract. Compare each signal's raw timestamps, declared types, exact values, duplicate multiplicity and source order through import, storage and raw queries. Preserve same-timestamp updates and their order, including changed-value collisions. Exercise projection and different batch boundaries so neither silently drops or reorders supported observations. Validate alignment separately; aligned timestamps and assembled row counts are not substitutes for raw observation comparisons. Any sparse export path requires an explicitly last-update-wins acceptance contract and must not be described as preserving every observation.

The Hoot repository handoff reports a corrected adapter contract and synthetic regressions for duplicates, collisions, projection and batching, with decoder behavior unchanged. Formatting, tests (65 passed), Clippy and package listing passed there; package/source scans found no private data or unexpected assets. These are upstream reported checks, not Hawk Scope verification. No upstream changes were committed; original recordings and existing imported libraries were untouched. Record the actual selected build/source identity rather than assuming these uncommitted changes are present in a released dependency. Historical build provenance remains incompletely attestable, and unsupported records and recovered tails limit completeness claims.

Private investigation report (local, temporary evidence; not a portable fixture or release prerequisite): `C:/Users/wtoth/AppData/Local/Temp/hoot-investigation-208ee7071f2e4c61a135086aafd6080d/investigation-report.txt`. The handoff identifies reproduction commands, artifact hashes, options, first divergences and verification in that report. This summary records the supplied handoff without copying private investigation artifacts into the repository.

## Existing importer cross-check

The existing bigdata binary imported all three Q5 files into an isolated library with no failed/skipped files, under 2026marea/qm5. [Source inspection](fixture-evidence/bigdata-q5-sources.json) reports 10,342 WPILog rows, 158,029 rio rows and 779,957 canivore rows. Those differ from standalone Hoot sparse timestamp counts. Use the selected decoder output as the integration baseline; these different physical counts are not interchangeable and need no separate decoder investigation here.

The old importer automatically estimated enable-edge offsets of 33,931,064 us for rio and 33,934,694 us for canivore, with low confidence. This is historical behavior only; it does not adopt alignment or alter production raw timestamps.

## Reproduction and remaining checks

- Run `uv run --with msgpack <this-folder>/fixture-evidence/inspect_wpilog.py` from the hawk-scope root. It uses the existing reader in ../wpilog-parser, not a second independent implementation.
- Hoot inspection: `../hoot-polars/target/release/hoot-polars.exe info <input> --json --semantic-stats`. Projection: `convert <input> <temporary-output> --signal RobotEnable`.
- [Tool hashes](fixture-evidence/tool-hashes.json) identify the binaries/reader used, not approved dependency pins. Source hashes are in the candidate manifest and WPILog observations.
- Framing and types follow the [WPILib format specification](https://raw.githubusercontent.com/wpilibsuite/allwpilib/main/datalog/doc/datalog.adoc).
- Before Hoot acceptance: verify preservation against `HootReader::updates` plus schema using the handoff contract above, expose its unsupported-signal diagnostics, verify application grouping decisions and validate packaged library integration on all targets. Decoder revalidation is out of scope.
- Application read-only enforcement, crash recovery and platform packaging were not tested here. REV remains deferred indefinitely.
