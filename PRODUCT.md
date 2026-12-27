# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

Static HTML/CSS in `website/`, no build step, hostable anywhere. Site copy in English.

## Users

External developers who keep their personal scripts in GitHub Gists and want to install and run them as a toolkit.

## Product Purpose

Oldowan is a Rust CLI that registers, caches and runs single-file tools from public GitHub Gists or local paths, written in any interpreted language. The site succeeds when an external developer understands it and installs it.

## Positioning

Every Gist tool is pinned to an immutable revision and verified by SHA-256 before it runs. Downloaded code is never executed by `add`, `sync` or `update`; new revisions require explicit review and acceptance.

## Operating Context

Terminal. Flow: `init`, `add`, `info`, `run`; `sync` restores pinned copies; `update` previews full source before acceptance.

## Capabilities and Constraints

- No daemon, database or telemetry.
- Public Gists only; no credentials read or sent. One file per tool; dependencies are not installed.
- Not a sandbox: scripts run with the user's permissions. SHA-256 detects cache changes, not publisher authenticity.
- `run` never accesses the network.
- Install: `cargo install oldowan` (published on crates.io, 0.1.0, by the author). The site's primary action.
- License: MIT. Version 0.1.0.
- Not yet available: authentication, private Gists, portable collections, multi-file tools, completion.
- The GitHub repository (`NeanderTeam/oldowan`) is private; do not link to it from the site.

## Brand Commitments

Name "Oldowan". Publisher: NeanderTech. Existing banner: `assets/oldowan-banner.jpg`.

## Evidence on Hand

`README.md` (commands, manifest format, security model), `CHANGELOG.md`, banner image. No users, testimonials, benchmarks or download numbers; do not invent any.

## Product Principles

- Never run code the user has not accepted.
- State security limits as plainly as security guarantees.
- Local and minimal over managed and featureful.
