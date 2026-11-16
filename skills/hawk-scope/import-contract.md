# Requested imports

Only a request identifying local files and placement authorizes import. An analysis
question does not authorize importing missing data. Discover robots and sessions
first; clarify ambiguous placement before writes. Use the existing library and
robot ID, with exactly one existing session ID or explicitly requested new-session
name. Creating a robot is outside this helper; request prepared placement if needed.

```
python <skill>/scripts/run_import.py --cli <absolute-cli> --library <existing-library> --evidence <outside-library> --robot ID --session ID <absolute-file> [<absolute-file> ...]
```

Use `--new-session NAME` instead of `--session ID` only on request. The helper
retains immutable arguments before dispatch. Actual ordered `data.files` or
`error.details` contain per-file outcomes. A nonzero batch exit does not roll back
successful siblings. Report each outcome and rediscover sources before analysis.
Only explicitly retry identified failures after checking existing sources; never
repeat the whole batch blindly. A timeout/uncertain outcome may have committed:
inspect discovered sources first and preserve the attempted input. No source file
or unrelated data is removed. Do not change mappings, alignment or global settings.
