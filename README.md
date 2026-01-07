# larder-pricing

Rust pricing engine for Larder.

The discount split also exists in C# (larder-api) and TypeScript (larder-storefront). Keeping the
three in step by hand is one of the polyrepo-tax scenarios in this demo.

```bash
cargo test --workspace
cargo run -p pricing-service
wasm-pack build crates/pricing-wasm --target bundler
```

History in this repository is synthetic; see the demo kit for the scenario map.
