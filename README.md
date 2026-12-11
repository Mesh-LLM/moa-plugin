# mesh-moa — Mixture-of-Agents plugin for Mesh LLM

Standalone plugin that exposes MeshLLM's Mixture-of-Agents committee through
the external plugin protocol. It registers the virtual model `mesh`: requests
for `model: "mesh"` fan out to a committee of worker models, arbitrate the
answers, and return one synthesized response. The host keeps model discovery,
placement, nested inference, accounting, and OpenAI-compatible response
framing; this plugin owns the committee orchestration.

## Install

```sh
mesh-llm plugins install mesh-moa
```

or point a `[[plugin]]` entry in `~/.mesh-llm/config.toml` at the released
binary:

```toml
[[plugin]]
name = "mesh-moa"
command = "/path/to/mesh-moa"
```

Then `mesh-llm serve`. The plugin is off unless the entry exists, and only
non-streaming text chat sent to `model: "mesh"` goes through the committee;
everything else uses core single-model routing.

## Crates

- [`crates/mesh-mixture-of-agents`](crates/mesh-mixture-of-agents/README.md) —
  the committee engine: fan-out, arbitration, refinement, reducer synthesis.
- [`crates/mesh-llm-moa-plugin`](crates/mesh-llm-moa-plugin/README.md) — the
  plugin wrapper that declares `virtual_model("mesh")` and serves it, plus the
  opt-in turn capture (`MESH_MOA_CAPTURE_PATH`).

## History

The two crates were extracted from
[Mesh-LLM/mesh-llm](https://github.com/Mesh-LLM/mesh-llm) (issues
[#3331](https://github.com/Mesh-LLM/mesh-llm/issues/3331)); their commit
history is preserved via `git filter-repo`. Until the host cleanup lands
there, MeshLLM still ships an in-process copy of these crates; this repo is
the external home going forward.

## Releases

Tags of the form `v*` trigger the release workflow, which builds `mesh-moa`
for Linux x86_64/aarch64, macOS aarch64, and Windows x86_64/aarch64, and
publishes a GitHub release with the archives (each contains the binary,
`plugin.toml`, and `README.md`).
