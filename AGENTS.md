<!-- hezric-kit: rev=9 -->
# Scope

GitHub hosts the canonical public product repository at Hezric/Lineup.

Lineup is a public Windows Rust product for managing startup entries. Read [the usage guide](docs/usage.md) before changing commands or manifests.

## Authorities

Start with [README](README.md). Before changing startup behavior read [current behavior](docs/features/startup-management.md). Before building or checking locally read [build from source](CONTRIBUTING.md#build-from-source) and [build cache](docs/features/build-cache.md). Before committing or releasing read [Git and checks](CONTRIBUTING.md#git-and-checks) and [Release](CONTRIBUTING.md#release). GitHub Issues is the tracker.

## Verification

After fetching dependencies run `cargo test -j 2 --locked`, `cargo build --release --locked`, `python3 tools/test_product_policy.py` and `python3 tools/product_policy.py` offline from a Git checkout. Run local Cargo commands through `pwsh -NoProfile -File scripts/with-build-cache.ps1 <tool> <arguments>`. Run `truing validate .` locally and `truing run .` before landing.

## Capability contracts

Update the corresponding `docs/features/` contract and tests together. Lineup does not prompt for elevation. A failed apply can leave an entry partially changed, so inspect its JSON report before retrying.

## Public collaboration

Obtain a one-time PIN before opening a public issue, pull request or discussion. Sign commits and release tags with SSH. Direct updates to linear main require verified signatures and green checks for the exact commit.

Public source, issues, PRs, commits, and documentation are English; `README.zh-CN.md` is the synchronized Chinese version of authoritative `README.md`, phrased natively rather than translated literally. The README and the GitHub About description keep a literary, humane voice; commands, options, and facts stay exact.

Before creating issues or planning delivery, read [Delivery and tracker](CONTRIBUTING.md#delivery-and-tracker). Before committing or integrating, read [Git and checks](CONTRIBUTING.md#git-and-checks). Before handing off, follow [Delivery closeout](CONTRIBUTING.md#delivery-closeout).
