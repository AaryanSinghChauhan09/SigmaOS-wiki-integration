# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `283fa23`)
- Add SECURITY.md (2026-12-02, `a6e1a41`)
- Add docs directory (2026-12-02, `fb194f0`)
- Add CHANGELOG.md (2026-12-02, `75d21cc`)
- enhance wiki integration with real implementation (2026-11-30, `78455ef`)
- Add See Also links and fix tools-sigmaos.sh permissions (2026-11-29, `417338c`)
- Add missing component files (AGENTS.md, tools-sigmaos.sh, README) (2026-11-29, `83ec754`)
- Implement real CLI replacing thin scaffold entry point (2026-11-29, `8e70d33`)
- Add .gitignore policy: *.md files moved to Wikis (2026-11-20, `698e7d1`)
- Add README and LICENSE (2026-11-16, `24867c1`)
- Add arch-wiki-integration component domain model (2026-11-16, `984c9ed`)

### Fixed

- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `a130622`)
- replace phantom Component boilerplate in main.rs with compiling entry (2026-11-17, `51b4353`)

### Changed

- Write wiki sync state atomically with owner-only permissions (2026-12-02, `4ee247a`)
- Update Cargo.lock (2026-12-01, `44f5c0f`)
- Document CLI usage in README (2026-11-29, `1e202e9`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `13e1158`)
- Remove wiki staging files (docs live in GitHub Wiki) (2026-11-21, `f45b141`)
- Initial wiki content for SigmaOS-SigmaOS-arch-wiki-integration component (2026-11-20, `998d72a`)
- Initial wiki content for SigmaOS-SigmaOS-arch-wiki-integration component (2026-11-20, `bb8f2d4`)
- Remove build artifacts and ignore target dir (2026-11-16, `4a98f38`)
