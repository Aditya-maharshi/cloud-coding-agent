# Rust core
- Dependency direction: `server -> engine -> domain`; `store`, `sandbox`, `githost` implement `domain` traits. `engine` never imports Docker, HTTP or GitHub crates.
- `engine` is tested with a fake `Brain` and fake `Sandbox`; it must not need Docker or an LLM.
- A state change and its event are written in one transaction.
- Failpoints: `failpoint!("name")` aborts the process when env `FAILPOINT=name`. Compiled only with the `failpoints` feature.
