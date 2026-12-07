# Changelog

All notable changes to this crate are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request.

## Unreleased

### Added

- Initialize the three-crate `lightercurl` workspace (`lightercurl-types`, `lightercurl-proto`, `lightercurl`) with Edition 2024, MSRV 1.95, `no_std` / `alloc` / `std` feature tiers, `#![forbid(unsafe_code)]`, and CI workflows.
