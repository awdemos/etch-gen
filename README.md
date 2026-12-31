# etch-gen

[![Sponsor on GitHub](https://img.shields.io/badge/Sponsor-GitHub%20Sponsors-ea4aaa?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/awdemos)

etch-gen is a Rust command line tool that turns a plain English description of a blockchain into a complete, standalone Rust crate built on the [Etch](https://github.com/awdemos/etch) architecture. It either asks a local or remote OpenAI-compatible large language model (LLM) endpoint for consensus parameters, or uses one of the built-in presets, and then renders the output from Handlebars templates.

## What It Does

- Takes a natural language prompt (for example, "fast block times for testing")
- Sends that prompt to an OpenAI-compatible chat completions endpoint and asks for a JSON design describing consensus, optimization weights, and network settings
- Parses the JSON response, validates it, and renders a full Rust crate from the templates in `src/templates`
- Can skip the LLM entirely and use a preset configuration instead

## What It Doesn't Do

- Does not guarantee the generated blockchain is secure or well parameterized
- Does not run the generated blockchain for you
- Does not train models or do on-device inference; it needs an LLM endpoint that is already running

## Prerequisites

- A Rust toolchain, version 1.75 or newer. If you do not have one, install it with [rustup](https://rustup.rs).
- For prompt-driven generation, an OpenAI-compatible LLM endpoint. The default base URL is `http://127.0.0.1:11435`, which is local, but `--api-url` accepts any host, local or remote. Whether the endpoint requires an API key or auth header depends on the server you point it at.
- Network access when you build the generated crate, since it is a normal Cargo project and will download its dependencies from crates.io.

## Quick Start

```bash
# Build etch-gen
cargo build --release

# Generate a crate from a prompt
./target/release/etch-gen generate \
  --prompt "A blockchain optimized for high throughput with fast block times and low scrypt difficulty for testing" \
  --output-dir ./generated

# Or generate from a preset, no LLM needed
./target/release/etch-gen preset fast-test --output-dir ./generated

# Check the generated crate
cd ./generated/<design_name>
cargo check
```

The repository's integration test generates a crate and runs `cargo check` on it, which is the level of confidence the tests provide. Nothing here claims the generated chain has been run end to end.

## CLI Reference

```
Usage: etch-gen <COMMAND>

Commands:
  generate  Generate a blockchain from a natural language prompt
  preset    Use a predefined configuration
  help      Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

### generate

```
Usage: etch-gen generate [OPTIONS] --prompt <PROMPT>

Options:
  -p, --prompt <PROMPT>          Natural language prompt describing the desired blockchain
  -o, --output-dir <OUTPUT_DIR>  Output directory [default: ./generated]
  -a, --api-url <API_URL>        LLM API base URL [default: http://127.0.0.1:11435]
  -m, --model <MODEL>            LLM model name [default: qwen2.5-coder-14b-instruct-q4-k-m]
      --benchmarks               Include benchmark module
  -h, --help                     Print help
```

### preset

```
Usage: etch-gen preset [OPTIONS] <PRESET>

Arguments:
  <PRESET>  [possible values: mainnet, fast-test]

Options:
  -o, --output-dir <OUTPUT_DIR>  [default: ./generated]
      --benchmarks               Include benchmark module
  -h, --help                     Print help
```

Run `./target/release/etch-gen <command> --help` for the values your build actually uses.

## Architecture

| Module | Responsibility |
|--------|---------------|
| `cli` | Clap command line argument parsing |
| `llm::client` | HTTP client for the OpenAI-compatible API, with retries |
| `llm::prompt` | System prompt template with the JSON schema |
| `llm::parser` | Extract and parse JSON from the model response |
| `design` | Design data structures and validation |
| `design::presets` | Offline fallback configurations |
| `factory::manifest` | Write the `Cargo.toml` for the output crate |
| `factory::renderer` | Render source templates with design parameters |
| `factory::writer` | Write generated files to disk |

## Design Parameters

The model is asked for a JSON object shaped like the example below. Treat it as an example shape rather than a fixed contract; `src/llm/prompt.rs` and `src/design` are the source of truth.

```json
{
  "design_name": "snake_case_identifier",
  "description": "human readable summary",
  "consensus": {
    "scrypt_n": 32768,
    "scrypt_r": 8,
    "scrypt_p": 1,
    "scrypt_len": 32,
    "target_block_time_secs": 120,
    "max_payloads_per_block": 1024,
    "payload_size_bytes": 256,
    "blocks_per_year": 262800,
    "difficulty_adjustment_period_blocks": 262800,
    "difficulty_vote_window_blocks": 1000,
    "block_reward": 500000000,
    "reward_decimals": 9,
    "max_supply": 21000000000000000,
    "prune_depth_blocks": 1000
  },
  "optimization": {
    "throughput_weight": 0.33,
    "latency_weight": 0.33,
    "disk_efficiency_weight": 0.34
  },
  "network": {
    "p2p_protocol_version": "0.1.0",
    "listen_port": 6262,
    "gossipsub_heartbeat_secs": 10
  }
}
```

The `scrypt_*` fields are the main tuning knobs. They are the cost parameters of the scrypt key derivation function used for proof of work: `scrypt_n` is the CPU/memory cost, `scrypt_r` the block size, `scrypt_p` the parallelization factor, and `scrypt_len` the derived key length. Raising `scrypt_n` makes mining harder and slower. `network` covers peer to peer (p2p) settings, including the libp2p gossipsub heartbeat interval used for message propagation between nodes.

## Testing

```bash
# Unit tests
cargo test --lib

# Integration tests (generates and compiles crates)
cargo test --test integration_test

# Parser tests
cargo test --test parser_test
```

## Contributing

`AGENTS.md` at the repository root holds guidance for contributors and coding agents working in this tree. `.cargo/config.toml` contains build settings that apply to this workspace.

## License

MIT
