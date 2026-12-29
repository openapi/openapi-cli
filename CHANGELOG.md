# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

---

## [0.2.0] - 2026-12-29

The CLI starts speaking European: a shared `--country` option opens the way to the Openapi® services outside Italy (see the roadmap in [#15](https://github.com/openapi/openapi-cli/issues/15)). This release also brings the first contributions from the community. Thank you!

### Added

- **`--country` option**: a shared country layer selects the country-specific endpoint of a service. It takes an ISO 3166-1 alpha-2 code (case-insensitive, `UK` as an alias for `GB`) or `EU` / `WW`, and defaults to `IT`, so existing scripts keep working. Unsupported countries fail before any request is sent ([#16](https://github.com/openapi/openapi-cli/issues/16), [#29](https://github.com/openapi/openapi-cli/pull/29)).

  ```bash
  openapi company start --country DE --code DE811115368
  ```

- `company start` supports Germany (`--country DE`).
- `oauthv2` command for the new OAuth v2 API on `oauth.openapi.com`, alongside the existing `oauth` command on `oauth.openapi.it`.
- Documentation of the callback model in `docs/callbacks.md`.

### Changed

- **Breaking:** service commands and scope aliases now use the official Openapi® console slugs from `oas/00-list.txt`. Legacy names such as `token`, `sms`, `cadastre`, `certified-email`, `chamber-of-commerce`, `exchange-rate`, `massive-rem`, `paying-bills`, `postal-service`, `real-estate`, `time-stamping` and `zip-codes` are replaced by `oauth`, `smsv2`, `catasto`, `pec`, `visurecamerali`, `exchange`, `pecmassiva`, `bollettini`, `ufficiopostale`, `realestate`, `marchetemporali` and `cap`.
- Declared Rust **1.85** as the minimum supported Rust version (`rust-version`), by [@mountaincoding](https://github.com/mountaincoding) ([#4](https://github.com/openapi/openapi-cli/issues/4), [#12](https://github.com/openapi/openapi-cli/pull/12)).
- Applied the Rust 2024 formatting style, now checked in CI, by [@mountaincoding](https://github.com/mountaincoding) ([#5](https://github.com/openapi/openapi-cli/issues/5), [#11](https://github.com/openapi/openapi-cli/pull/11)).

### Security

- Updated `Cargo.lock`, which resolves the advisories reported by `cargo audit`. A new workflow checks dependencies against the RustSec database on every push and pull request, and every Monday. By [@SharpNetOps](https://github.com/SharpNetOps) ([#7](https://github.com/openapi/openapi-cli/issues/7), [#14](https://github.com/openapi/openapi-cli/pull/14)).

---

## [0.1.1] - 2026-04-02

### Added

- **Scope alias `all`** — passing `--scopes all` when creating a token now expands to every available scope returned by the API. The keyword is case-insensitive (`ALL`, `All`, etc. are all valid).

  ```bash
  openapi oauth create --scopes all
  ```

- Global `--who` easter egg powered by the external `billy-ray` crate.

### Changed

- Updated `billy-ray` dependency to `0.1.1`.
- Refined command handling so global flags can work without forcing a subcommand.

---

## [0.1.0] - 2026-02-16

### Added

- First public release of the Openapi CLI
- Token management: `create`, `list`, `revoke`, `scopes`, `credit`
- Scope aliases — use short service names instead of full scope strings when creating tokens
- Method filtering for scope aliases (`post:smsv2`, `get:company`, …)
- Sandbox mode via `-S` / `--sandbox` flag
- Service commands: `ai`, `automotive`, `bollettini`, `cap`, `catasto`, `company`, `docuengine`, `domains`, `esignature`, `exchange`, `geocoding`, `invoice`, `marchetemporali`, `oauth`, `pec`, `pecmassiva`, `pdf`, `realestate`, `risk`, `sdi`, `smsv2`, `trust`, `ufficiopostale`, `visengine`, `visurecamerali`
- `info` command to verify environment variables and token scopes
