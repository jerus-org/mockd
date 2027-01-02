# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/)
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- deps: lock file maintenance(pr [#849])
- deps: update rust crate jiff to 1.1.1(pr [#847])
- deps: update rust crate rand to 0.10.5(pr [#848])
- deps: lock file maintenance(pr [#850])
- deps: update dependency toolkit to v9(pr [#853])
- deps: lock file maintenance(pr [#854])

## [0.6.0] - 2026-12-06

### Added

- BREAKING: return jiff::Timestamp from datetime dates(pr [#825])
- Luhn-valid card numbers matched to their issuer(pr [#834])
- support more card issuers, and generate every digit(pr [#839])
- seed generators, expose random_data(pr [#846])

### Changed

- refactor-replace chrono with jiff internally(pr [#824])
- docs-add CLAUDE.md with agent rules(pr [#823])
- chore-bump toolkit to 8.1.1(pr [#827])
- chore-add verify-signatures policy(pr [#828])
- chore-turn on the verify-signatures hard stop(pr [#829])

### Fixed

- deps: lock file maintenance(pr [#816])
- deps: lock file maintenance(pr [#817])
- deps: update rust crate rand to 0.10.4(pr [#818])
- deps: update rust crate uuid to 1.29.3(pr [#819])
- deps: lock file maintenance(pr [#820])
- unique: seed uuid_v1 with real Unix time(pr [#830])
- datetime: sample date_range beyond 1677-2262(pr [#831])
- password: return the requested length(pr [#843])
- random: reach the top of inclusive ranges(pr [#841])
- misc: replace simplerand with fastrand(pr [#844])
- vehicle: generate realistic model years(pr [#845])

## [0.5.4] - 2026-11-01

### Changed

- ci-run sonarcloud security on main(pr [#800])
- chore-remove redundant toolkit/label job(pr [#803])

### Fixed

- deps: update rust crate rand to v0.10.1 [security](pr [#791])
- deps: update dependency toolkit to v6.1.4(pr [#794])
- deps: update rust crate rand to 0.10.1(pr [#792])
- deps: update rust crate uuid to 1.23.1(pr [#793])
- deps: update dependency toolkit to v6.2.0(pr [#795])
- deps: update dependency toolkit to v6.3.0(pr [#798])
- deps: update rust crate chrono to 0.4.45(pr [#796])
- deps: update rust crate uuid to 1.23.3(pr [#797])
- deps: update dependency toolkit to v6.4.2(pr [#799])
- deps: bump anyhow to 1.0.103 (RUSTSEC-2026-0190)(pr [#801])
- deps: update dependency toolkit to v6.6.2(pr [#804])
- deps: update dependency toolkit to v7(pr [#807])
- deps: lock file maintenance(pr [#802])
- deps: update rust crate rand to 0.10.2(pr [#805])
- deps: update rust crate uuid to 1.24.1(pr [#806])
- deps: lock file maintenance(pr [#808])
- deps: update dependency toolkit to v7.4.0(pr [#809])
- deps: update rust crate uuid to 1.26.1(pr [#810])
- deps: lock file maintenance(pr [#811])
- deps: update dependency toolkit to v8(pr [#814])
- deps: update rust crate rand to 0.10.3(pr [#812])
- deps: update rust crate uuid to 1.28.0(pr [#813])
- deps: lock file maintenance(pr [#815])

## [0.5.3] - 2026-03-28

### Changed

- chore-migrate CI to circleci-toolkit 6.0.0(pr [#788])

### Fixed

- remove jq from tools verification(pr [#789])
- deps: update rust crate uuid to 1.23.0(pr [#790])

## [0.5.2] - 2026-03-14

### Changed

- docs-fix PRLOG unreleased section for v0.5.0 and v0.5.1(pr [#782])
- ci-migrate to 3-file pipeline model at toolkit 4.11.0(pr [#783])
- ci-ignore main in test_features matrix(pr [#784])
- ci-ignore main in test_doc_build(pr [#787])

### Fixed

- deps: update rust crate chrono to 0.4.44(pr [#785])
- deps: update rust crate uuid to 1.22.0(pr [#786])

## [0.5.1] - 2026-02-21

### Fixed

- deps: update rust crate rand to 0.10.0(pr [#780])
- deps: update rust crate uuid to 1.21.0(pr [#781])

## [0.5.0] - 2026-01-21

### Added

- BREAKING: migrate to circleci-toolkit v4.2.1(pr [#774])
- add security improvements to CI(pr [#778])

### Changed

- chore-add standard config files(pr [#775])
- refactor-convert to workspace structure(pr [#777])

### Fixed

- deps: update rust crate chrono to 0.4.43(pr [#776])
- deps: update dependency toolkit to v4.4.3(pr [#779])

## [0.4.56] - 2025-12-21

### Fixed

- deps: update dependency toolkit to v3(pr [#773])
- deps: update rust crate uuid to 1.19.0(pr [#772])

## [0.4.55] - 2025-11-21

### Fixed

- deps: update dependency toolkit to v2.16.0(pr [#770])

## [0.4.54] - 2025-10-21

### Fixed

- deps: update dependency toolkit to v2.13.4(pr [#769])

## [0.4.53] - 2025-09-22

### Changed

- 🔥 chore(changelog)-remove CHANGELOG.md file(pr [#766])
- 👷 ci(config)-update pipeline flags and conditions(pr [#767])
- Update-changelog-file-references-in-release-config(pr [#768])

### Fixed

- deps: update dependency toolkit to v2.13.0(pr [#765])

## [0.4.52] - 2025-09-21

### Changed

- 🔧 chore(github)-remove dependabot configuration(pr [#762])

### Fixed

- deps: update rust crate uuid to 1.18.1(pr [#764])
- deps: update rust crate chrono to 0.4.42(pr [#763])

## [0.4.51] - 2025-08-21

### Security

- Dependencies: bump rand from 0.9.1 to 0.9.2(pr [#757])
- Dependencies: bump simplerand from 1.5.1 to 1.6.0(pr [#758])
- Dependencies: bump uuid from 1.17.0 to 1.18.0(pr [#759])

## [0.4.50] - 2025-07-21

### Security

- Dependencies: update dependency toolkit to v2.12.1(pr [#756])

## [0.4.49] - 2025-06-21

### Security

- Dependencies: update rust crate uuid to 1.17.0(pr [#755])

## [0.4.48] - 2025-05-21

### Changed

- 🔧 chore(config)-update renovate schedule(pr [#753])
- 🔧 chore(config)-update renovate schedule time(pr [#754])

## [0.4.47] - 2025-05-02

### Security

- Dependencies: update rust crate chrono to 0.4.41(pr [#751])

## [0.4.46] - 2025-04-25

### Security

- Dependencies: update dependency toolkit to v2.7.1(pr [#748])
- Dependencies: bump rand from 0.9.0 to 0.9.1(pr [#749])
- Dependencies: update dependency toolkit to v2.9.1(pr [#750])

## [0.4.45] - 2025-03-28

### Security

- Dependencies: update dependency toolkit to v2.5.1(pr [#747])

## [0.4.44] - 2025-03-21

### Changed

- 🔥 chore(workflows)-remove rust security audit workflow(pr [#745])
- 🔥 chore(workflows)-remove scorecards analysis workflow(pr [#746])

### Security

- Dependencies: bump uuid from 1.15.1 to 1.16.0(pr [#742])
- Dependencies: update actions/upload-artifact action to v4.6.2(pr [#743])
- Dependencies: update github/codeql-action action to v3.28.12(pr [#744])

## [0.4.43] - 2025-03-14

### Security

- Dependencies: update github/codeql-action action to v3.28.11(pr [#741])

## [0.4.42] - 2025-03-07

### Security

- Dependencies: bump chrono from 0.4.39 to 0.4.40(pr [#737])
- Dependencies: update dependency toolkit to v2.1.0(pr [#739])
- Dependencies: update rust crate uuid to 1.15.1(pr [#740])

## [0.4.41] - 2025-02-28

### Security

- Dependencies: bump uuid from 1.13.2 to 1.14.0(pr [#732])
- Dependencies: update actions/upload-artifact action to v4.6.1(pr [#733])
- Dependencies: update dependency toolkit to v2.0.10(pr [#734])
- Dependencies: update github/codeql-action action to v3.28.10(pr [#735])
- Dependencies: update ossf/scorecard-action action to v2.4.1(pr [#736])

## [0.4.40] - 2025-02-21

### Security

- Dependencies: update rust crate uuid to 1.13.2(pr [#731])

## [0.4.39] - 2025-02-14

### Security

- Dependencies: update github/codeql-action action to v3.28.9(pr [#730])

## [0.4.38] - 2025-02-07

### Security

- Dependencies: update rust crate uuid to 1.13.1(pr [#729])

## [0.4.37] - 2025-01-31

### Changed

- chore(config)-migrate renovate config(pr [#726])

### Security

- Dependencies: bump rand from 0.8.5 to 0.9.0(pr [#727])
- Dependencies: update github/codeql-action action to v3.28.8(pr [#728])

## [0.4.36] - 2025-01-24

### Security

- Dependencies: bump uuid from 1.11.1 to 1.12.0(pr [#722])
- Dependencies: update dependency toolkit to v2.0.4(pr [#723])
- Dependencies: update github/codeql-action action to v3.28.3(pr [#724])
- Dependencies: update rust crate uuid to 1.12.1(pr [#725])

## [0.4.35] - 2025-01-17

### Changed

- ci(circleci)-add no_release job to workflows with failure dependency(pr [#718])

### Security

- Dependencies: bump uuid from 1.11.0 to 1.11.1(pr [#719])
- Dependencies: update actions/upload-artifact action to v4.6.0(pr [#721])
- Dependencies: update github/codeql-action action to v3.28.1(pr [#720])

## [0.4.34] - 2025-01-11

### Changed

- ci(circleci)-update workflow to include save_next_version job before make_release(pr [#717])

### Security

- Dependencies: update dependency toolkit to v2(pr [#716])

## [0.4.33] - 2024-12-27

### Security

- Dependencies: bump simplerand from 1.5.0 to 1.5.1(pr [#713])
- Dependencies: update github/codeql-action action to v3.28.0(pr [#715])
- Dependencies: update dependency toolkit to v1.23.0(pr [#714])

## [0.4.32] - 2024-12-20

### Security

- Dependencies: update github/codeql-action action to v3.27.9(pr [#709])
- Dependencies: update dependency toolkit to v1.20.2(pr [#710])
- Dependencies: update actions/upload-artifact action to v4.5.0(pr [#711])
- Dependencies: update rust crate simplerand to 1.5.0(pr [#712])

## [0.4.31] - 2024-12-13

### Security

- Dependencies: bump chrono from 0.4.38 to 0.4.39(pr [#708])

## [0.4.30] - 2024-12-07

### Security

- Dependencies: update github/codeql-action action to v3.27.6(pr [#707])

## [0.4.29] - 2024-11-22

### Security

- Dependencies: update github/codeql-action action to v3.27.5(pr [#706])

## [0.4.28] - 2024-11-15

### Security

- Dependencies: update dependency toolkit to v1.16.0(pr [#700])
- Dependencies: update dependency toolkit to v1.18.0(pr [#701])
- Dependencies: update dependency toolkit to v1.19.0(pr [#702])
- Dependencies: update github/codeql-action action to v3.27.1(pr [#703])
- Dependencies: update github/codeql-action action to v3.27.2(pr [#704])
- Dependencies: update github/codeql-action action to v3.27.4(pr [#705])

## [0.4.27] - 2024-11-02

### Security

- Dependencies: update dependency toolkit to v1.14.0(pr [#698])
- Dependencies: update dependency toolkit to v1.15.0(pr [#699])

## [0.4.26] - 2024-10-26

### Security

- Dependencies: update github/codeql-action action to v3.27.0(pr [#696])
- Dependencies: update actions/checkout action to v4.2.2(pr [#697])

## [0.4.25] - 2024-10-19

### Security

- Dependencies: update github/codeql-action action to v3.26.13(pr [#694])
- Dependencies: update rust crate uuid to 1.11.0(pr [#695])

## [0.4.24] - 2024-10-12

### Security

- Dependencies: update actions/upload-artifact action to v4.4.3(pr [#693])

## [0.4.23] - 2024-10-12

### Security

- Dependencies: update actions/upload-artifact action to v4.4.1(pr [#690])
- Dependencies: update actions/checkout action to v4.2.1(pr [#691])
- Dependencies: update github/codeql-action action to v3.26.12(pr [#692])

## [0.4.22] - 2024-10-05

### Security

- Dependencies: update github/codeql-action action to v3.26.10(pr [#688])
- Dependencies: update github/codeql-action action to v3.26.11(pr [#689])

## [0.4.21] - 2024-09-28

### Added

- update renovate config to enable jerus-org/circleci-toolkit and add sourceUrl(pr [#686])

### Security

- Dependencies: update github/codeql-action action to v3.26.9(pr [#684])
- Dependencies: update actions/checkout action to v4.2.0(pr [#685])
- Dependencies: update dependency toolkit to v1.11.0(pr [#687])

## [0.4.20] - 2024-09-21

### Security

- Dependencies: update github/codeql-action action to v3.26.8(pr [#683])

## [0.4.19] - 2024-09-14

### Added

- add rangeStrategy option to renovate configuration(pr [#679])

### Changed

- chore(circleci)-update toolkit orb to version 1.5.0 and modify pipeline parameters(pr [#681])

### Security

- Dependencies: update rust crate uuid to 1.10.0(pr [#680])
- Dependencies: update github/codeql-action action to v3.26.7(pr [#682])

## [0.4.18] - 2024-08-31

### Security

- Dependencies: update actions/upload-artifact action to v4.4.0(pr [#678])

## [0.4.17] - 2024-08-31

### Security

- Dependencies: update github/codeql-action action to v3.26.6(pr [#677])

## [0.4.16] - 2024-08-24

### Changed

- ci-upgrade jerus-org/circleci-toolkit orb version from 0.24.1 to 1.1.0(pr [#672])
- ci-update toolkit version to 1.4.2 and add update_pcu(pr [#674])
- ci-update circleci-toolkit version from 1.4.2 to 1.4.3(pr [#676])

### Security

- Dependencies: update github/codeql-action action to v3.26.4(pr [#673])
- Dependencies: update github/codeql-action action to v3.26.5(pr [#675])

## [0.4.15] - 2024-08-17

### Security

- Dependencies: update github/codeql-action action to v3.26.1(pr [#669])
- Dependencies: update github/codeql-action action to v3.26.2(pr [#670])

## [0.4.14] - 2024-08-10

### Security

- Dependencies: update actions/upload-artifact action to v4.3.6(pr [#667])
- Dependencies: update github/codeql-action action to v3.26.0(pr [#668])

## [0.4.13] - 2024-08-03

### Changed

- ci-add bot-check context to toolkit/make_release workflow(pr [#665])

### Security

- Dependencies: update ossf/scorecard-action action to v2.4.0(pr [#664])
- Dependencies: update github/codeql-action action to v3.25.15(pr [#663])
- Dependencies: update actions/upload-artifact action to v4.3.5(pr [#666])

## [0.4.12] - 2024-07-27

### Changed

- ci-update toolkit version and refactor to multi-pipelines(pr [#662])

### Security

- Dependencies: update github/codeql-action action to v3.25.13(pr [#660])
- Dependencies: update github/codeql-action action to v3.25.14(pr [#661])

## [0.4.11] - 2024-07-13

### Security

- Dependencies: update github/codeql-action action to v3.25.12(pr [#659])

## [0.4.10] - 2024-07-06

### Changed

- ci-update scorecards github actions(pr [#656])

### Security

- Dependencies: update actions/upload-artifact action to v4.3.4(pr [#658])

## [0.4.9] - 2024-07-01

### Changed

- ci-remove specific version configuration for toolkit/make_release job(pr [#655])

## [0.4.8] - 2024-07-01

### Changed

- chore-update jerus-org/circleci-toolkit orb version to 0.4.0(pr [#645])
- chore(pr [#645])
- ci-adopt orb v0.8.0 and setup config script for early exit on commits by bot(pr [#648])
- chore-upgrade jerus-org/circleci-toolkit orb from 0.8.3 to 0.9.0(pr [#649])
- ci-update circleci-toolkit version from 0.9.0 to 0.9.1(pr [#650])
- ci-upgrade jerus-org/circleci-toolkit version to 0.9.2(pr [#651])
- ci-upgrade jerus-org/circleci-toolkit to 0.9.3(pr [#652])
- ci-upgrade jerus-org/circleci-toolkit orb version from 0.9.3 to 0.9.4(pr [#653])
- ci-remove 'v' prefix from version number in toolkit/make_release job(pr [#654])

### Security

- Dependencies: update github/codeql-action digest to 79e9a50(pr [#647])
- Dependencies: update ossf/scorecard-action digest to 09f6ba3(pr [#646])

## [0.4.7] - 2024-06-26

### Changed

- chore-conform to keep-a-changelog standards(pr [#634](https://github.com/jerus-org/mockd/pull/634))
- docs-fix CircleCI badge in readme(pr [#635](https://github.com/jerus-org/mockd/pull/635))
- ci-adopt toolkit orb(pr [#641])
- docs(pr [#642])
- chore-disable automatic updates for jerus-org/circleci-toolkit package(pr [#643])
- chore-prepare for release using toolkit release job(pr [#644])

### Security

- Dependencies: update ossf/scorecard-action digest to 0a8153a(pr [#638](https://github.com/jerus-org/mockd/pull/638))
- Dependencies: update github/codeql-action digest to bd2ebac(pr [#637](https://github.com/jerus-org/mockd/pull/637))
- Dependencies: update actions/checkout digest to 692973e(pr [#636](https://github.com/jerus-org/mockd/pull/636))
- Dependencies: update github/codeql-action digest to ce5603b(pr [#639](https://github.com/jerus-org/mockd/pull/639))
- Dependencies: update github/codeql-action digest to 9b7c22c(pr [#640])

## [0.4.6] - 2024-05-17

## [0.4.5] - 2024-05-16

## [0.4.4] - 2024-05-15

## [0.4.3] - 2023-12-16

## [0.4.2] - 2023-12-09

## [0.4.1] - 2022-12-05

### Changed

- Update actions/checkout digest to 5c3ccc2
- Update github/codeql-action digest to 4fddc51
- Update actions/checkout digest to bf08527
- Update rust crate uuid to 1.2
- Update ossf/scorecard-action digest to 629da1f
- Update ossf/scorecard-action digest to 20cdd14
- Update github/codeql-action digest to 26df9a9
- Update github/codeql-action digest to bab5a14
- Update github/codeql-action digest to def4f60
- Update github/codeql-action digest to c719ec0
- Update github/codeql-action digest to 187515b
- Update github/codeql-action digest to f0a052e
- Update github/codeql-action digest to 7e73ded
- Update github/codeql-action digest to 9dac9f7
- Update ossf/scorecard-action digest to b8b2b68
- Update github/codeql-action digest to 160613c
- Update github/codeql-action digest to a631f4b
- Update github/codeql-action digest to 9af9a11
- Update github/codeql-action digest to b1c26c4
- Update github/codeql-action digest to 0d9b15c
- Update github/codeql-action digest to 4acf201
- Update github/codeql-action digest to 62b14cb
- Bool generates true and false

### Fixed

- Update chronos to 4.0.23
- Adopt from_timestamp_opt
- Fix nextsv argument identification
- Random bool never returned true (thanks [Ekleog])
- usize for words::sentence (thanks [Ekleog])

## [0.4.0] - 2022-10-31

### Added

- ✨ Place payment module behind payment feature
- ✨ All feature to enable all features.
- Basic Test first to fail testing quickly
- Setup person feature for person module.
- ✨ Place the generator module behind a feature flag
- ✨ Place modules behind features and adaptions
- ✨ Put name module behind feature flag
- ✨ Place address module behind feature flag
- ✨ Place company module behind feature flag
- ✨ Put job module behind a feature flag
- ✨ Put words module behind a feature flag
- ✨ Put hipster module behind a feature flag
- ✨ Put misc module behind feature flag
- ✨ Put vehicle module behind feature flag
- ✨ Put user agent module behind a feature flag
- ✨ Put unique module behind a feature flag
- ✨ Put status_code module behind feature
- ✨ Put password module behind feature
- 🐛 Remove misc dependencies on other modules
- Feature
- ✨ Add datetime feature to change test set
- ✨ Complete move of datetime and documentation
- ✨ Put log-level module behind a feature flag
- ✨ Put language module behind a feature flag
- ✨ Put file module behind feature flag
- ✨ Put currency, module behind a feature
- ✨ Put color module behind feature and rename to colour
- ✨ Put bool_rand behind a feature
- ✨ Put the beer module behind a feature.
- ✨ Put animal module behind feature
- ✨ Put image module behind a feature

### Changed

- Bring ciLOG up-to-date
- Update documentation as requires feature to be set.
- Document feature requirement for person module
- Update generator module docs to include reference to feature
- ✨ Update crate documentation for features
- Adopt custom docker image
- Release job to
- Second workflow and triggers
- 🎨 Combined generators and data into a payment module
- 🎨 Removed unnecessary command configurations
- Update Release Drafter with more complex release configuration
- Test the features provided in the crate

### Fixed

- 🐛 Insufficient indentation in config file
- Config type
- With the benefit of a yaml linter :)
- Simplify by removing command config
- 🐛 job name correction
- Update github/codeql-action digest to 7b66e72 ([#45](https://github.com/jerusdp/nextsv/issues/45))
- Update googlecloudplatform/release-please-action action to v3.2.2
- Correct references to person data in other modules
- Update github/codeql-action digest to 96bc9c3 ([#47](https://github.com/jerusdp/nextsv/issues/47))
- Update github/codeql-action digest to dd56e95 ([#48](https://github.com/jerusdp/nextsv/issues/48))
- Update github/codeql-action digest to 7c55012 ([#49](https://github.com/jerusdp/nextsv/issues/49))
- Update github/codeql-action digest to 38fc5eb ([#50](https://github.com/jerusdp/nextsv/issues/50))
- Update github/codeql-action digest to 1fae5bf ([#51](https://github.com/jerusdp/nextsv/issues/51))
- Update github/codeql-action digest to e655565 ([#52](https://github.com/jerusdp/nextsv/issues/52))
- Update github/codeql-action digest to 657c2f3 ([#53](https://github.com/jerusdp/nextsv/issues/53))
- Update github/codeql-action digest to aaff818 ([#55](https://github.com/jerusdp/nextsv/issues/55))
- Update github/codeql-action digest to f0705a6 ([#56](https://github.com/jerusdp/nextsv/issues/56))
- Update googlecloudplatform/release-please-action action to v3.2.5
- Update actions/upload-artifact digest to 3cea537
- Update dependency cimg/rust to v1.61
- Update github/codeql-action digest to 822fe5e
- Update rust crate uuid to 1.1
- Update github/codeql-action digest to dbe6f21
- Update github/codeql-action digest to 69e0990
- Update googlecloudplatform/release-please-action action to v3.2.6
- Update github/codeql-action digest to ccf479d
- Update github/codeql-action digest to 29a2159
- Update github/codeql-action digest to 81b419c
- Update github/codeql-action digest to df05122
- Update github/codeql-action digest to 2e80c74
- Update github/codeql-action digest to 2e111b2
- Update github/codeql-action digest to 30fe0a5
- Update github/codeql-action digest to 31367d4
- Update github/codeql-action digest to 47dc295
- Update github/codeql-action digest to 2e0c6ca
- Update github/codeql-action digest to a965b69
- Update github/codeql-action digest to 4efa7d6
- Update github/codeql-action digest to 47bcabd
- Update github/codeql-action digest to 37d8b51
- Update github/codeql-action digest to e8c48cc
- Update github/codeql-action digest to 3ea10cc
- Update github/codeql-action digest to ca8a203
- Update googlecloudplatform/release-please-action action to v3.2.7
- Update googlecloudplatform/release-please-action action to v3.2.8
- Update github/codeql-action digest to ea8fb21
- Update github/codeql-action digest to 688508d
- Update github/codeql-action digest to 1e7f770
- Update github/codeql-action digest to d750c6d
- Update github/codeql-action digest to 548f07e
- Update github/codeql-action digest to d8c9c72
- Update dependency cimg/rust to v1.62
- Update github/codeql-action digest to ba95eeb
- Update github/codeql-action digest to b8bd06e
- Update github/codeql-action digest to 8171514
- Update github/codeql-action digest to bbc2e70
- Update github/codeql-action digest to b100b75
- Update github/codeql-action digest to 495c200
- Update github/codeql-action digest to 19d025e
- Update ossf/scorecard-action digest to 34bc6b1
- Update ossf/scorecard-action digest to 1a2e1e9
- Update github/codeql-action digest to 329cb8b
- Update ossf/scorecard-action digest to e0d6e3e
- Update github/codeql-action digest to 1a0331c
- Update github/codeql-action digest to 9990b40
- Update github/codeql-action digest to cade2b5
- Update rust crate chrono to 0.4.20
- Update rust crate chrono to 0.4.21
- Update github/codeql-action digest to 07720c7
- Update ossf/scorecard-action digest to f332b68
- Update github/codeql-action digest to a6d0901
- Update github/codeql-action digest to b659ce5
- Update github/codeql-action digest to c12cfbc
- Update github/codeql-action digest to 5836ad9
- Update github/codeql-action digest to 680d08e
- Update rust crate chrono to 0.4.22
- Update ossf/scorecard-action digest to b3109e5
- (misc) remove duplicates in street list
- Update github/codeql-action digest to b3adcb7
- Update github/codeql-action digest to ca10a6d
- Update github/codeql-action digest to b0d61cf
- Update github/codeql-action digest to 9b7fa3d
- Update github/codeql-action digest to 5502fef
- Update github/codeql-action digest to 66bb63a
- Update github/codeql-action digest to 53a7a27
- Update cimg/rust docker tag to v1.63
- 1.63 clippy compliance
- 1.63 clippy compliance
- Missing brace
- Remove incorrectly placed brace
- Update github/codeql-action digest to c2c0a29
- Update ossf/scorecard-action digest to 7bd84a0
- Update github/codeql-action digest to 1cd5043
- Update ossf/scorecard-action digest to 94f1815
- Update github/codeql-action digest to 92c650b
- Update ossf/scorecard-action digest to dd5015a
- Sleep to ensure random number gen
- Missing semicolon
- Missing colon
- Update github/codeql-action digest to a59fbe2
- Capitalisation
- Update ossf/scorecard-action digest to 3cb9305
- Update ossf/scorecard-action digest to 9b15950
- Update github/codeql-action digest to d92a91c
- Update github/codeql-action digest to d05538f
- Update github/codeql-action digest to 70426bb
- Update ossf/scorecard-action digest to d4f9a7a

## [0.3.0] - 2022-05-01

### Added

- ✨ Documentation meta config and directives in lib.rs

### Changed

- Documentation of module including basic usage example
- Add documentation to the address module
- Document the random selection of the street format
- Document functions in misc.rs
- Document testify and mark helper modules as pub(crate)
- Validated code provided in documentation and resolved errors
- Document the animal module
- Documentation for the beer module
- Documentation for bool_rand module
- Documentation for color module
- Documentation for company module
- Documentation for contact module
- Documentation for currency module
- Documentation for Datetime module
- Documentation for file module
- Documentation for generator module
- Documentation for hacker module
- Documentation for the hipster module
- Documentation for image module.
- Documentation for internet module
- Documentation for the job module.
- Documentation for language module.
- Documentation for log_level module.
- Documentation for the name module.
- Documentation for password module.
- 🐛 Fix description of password generator function documentation.
- Documentation for payments module.
- Dcumentation for Payment module
- Documentation for person module.
- Documentation for status_code module.
- Documentation for the unique module.
- Documentation for user agent module.
- Documentation or the vehicle module.
- Documentation for words module.
- Update readme and remove documentation redirecting to docs.rs.
- Update version to 0.3.0
- Release 0.3.0
- 🎨 Update UUID to version 1.0.0
- 🐛 Fix doc tests in hiptster module
- ✨ Rust tests on CircleCI
- ⚡️ Remove tests on Github Actions as transferred to Circle CI
- Automerge updates to maintenance github actions
- Disable Release Please; add Release Drafter

### Fixed

- Update actions/checkout digest to add3486
- Update ossf/scorecard-action digest to 095116e
- Update github/codeql-action digest to 2d80fe8
- Update github/codeql-action digest to baf90d1
- 🐛 Select street_name data from STREET_NAME dictionary
- 🐛 Return longitude function call if guards fall on longitude_in_range inputs
- 🐛 Correct headers for documentation for job and language modules.
- 🐛 ci generate to pick where the random data is based on dictionary list.
- Update ossf/scorecard-action digest to d79d8bf
- 🐛 Errors in documentation tests in interest and bool_rand modules.
- 🐛 Provide all required code examples
- Update actions/upload-artifact digest to 09a5d6a
- Update github/codeql-action digest to 7286114
- Update actions/checkout digest to 2541b12
- Update github/codeql-action digest to 6ed7f70 ([#32](https://github.com/jerusdp/nextsv/issues/32))
- Update github/codeql-action digest to 0c3c093
- Update github/codeql-action digest to ceeddf2 ([#34](https://github.com/jerusdp/nextsv/issues/34))
- Release Please needs write access.
- 🐛 write permission required for pull-requests for release please
- 🐛 Update Release please action to use v3.2.1

## [0.2.0] - 2022-03-06

### Added

- ✨ Generators based on Fakeit with security fixes

### Changed

- Update readme based on the fakeit readme and jerudsp readme standards for buttons
- Release 0.2.0
- Add permissions to github actions
- Add renovate configuration
- Update settings
- Add renovate.json
- Update actions/upload-artifact commit hash to 6673cd0

### Fixed

- Update github/codeql-action commit hash to 308528b
- Update ossf/scorecard-action commit hash to 32323c1
- Update rust crate rand to 0.8.5
- Update rust crate simplerand to 1.3.0
- Update actions/checkout action to v3
- Update actions/checkout commit hash to 2d1c119

## [0.1.1] - 2022-02-27

### Changed

- Release 0.1.1

### Fixed

- 🐛 Too many keywords for crates.io

## [0.1.0] - 2022-02-27

### Added

- ✨ Initial package definition

### Changed

- ✨ Initial Code Setup
- ✨ Initial CI set for Rust Project
- Update minversion to first Edition 2021 version: 1.56
- Release 0.1.0

[#765]: https://github.com/jerus-org/mockd/pull/765
[Ekleog]: https://github.com/Ekleog
[#641]: https://github.com/jerus-org/mockd/pull/641
[#642]: https://github.com/jerus-org/mockd/pull/642
[#643]: https://github.com/jerus-org/mockd/pull/643
[#640]: https://github.com/jerus-org/mockd/pull/640
[#644]: https://github.com/jerus-org/mockd/pull/644
[#645]: https://github.com/jerus-org/mockd/pull/645
[#646]: https://github.com/jerus-org/mockd/pull/646
[#648]: https://github.com/jerus-org/mockd/pull/648
[#647]: https://github.com/jerus-org/mockd/pull/647
[#649]: https://github.com/jerus-org/mockd/pull/649
[#650]: https://github.com/jerus-org/mockd/pull/650
[#651]: https://github.com/jerus-org/mockd/pull/651
[#652]: https://github.com/jerus-org/mockd/pull/652
[#653]: https://github.com/jerus-org/mockd/pull/653
[#654]: https://github.com/jerus-org/mockd/pull/654
[#655]: https://github.com/jerus-org/mockd/pull/655
[#656]: https://github.com/jerus-org/mockd/pull/656
[#658]: https://github.com/jerus-org/mockd/pull/658
[#659]: https://github.com/jerus-org/mockd/pull/659
[#660]: https://github.com/jerus-org/mockd/pull/660
[#661]: https://github.com/jerus-org/mockd/pull/661
[#662]: https://github.com/jerus-org/mockd/pull/662
[#664]: https://github.com/jerus-org/mockd/pull/664
[#663]: https://github.com/jerus-org/mockd/pull/663
[#665]: https://github.com/jerus-org/mockd/pull/665
[#666]: https://github.com/jerus-org/mockd/pull/666
[#667]: https://github.com/jerus-org/mockd/pull/667
[#668]: https://github.com/jerus-org/mockd/pull/668
[#669]: https://github.com/jerus-org/mockd/pull/669
[#670]: https://github.com/jerus-org/mockd/pull/670
[#672]: https://github.com/jerus-org/mockd/pull/672
[#674]: https://github.com/jerus-org/mockd/pull/674
[#673]: https://github.com/jerus-org/mockd/pull/673
[#675]: https://github.com/jerus-org/mockd/pull/675
[#676]: https://github.com/jerus-org/mockd/pull/676
[#677]: https://github.com/jerus-org/mockd/pull/677
[#678]: https://github.com/jerus-org/mockd/pull/678
[#679]: https://github.com/jerus-org/mockd/pull/679
[#681]: https://github.com/jerus-org/mockd/pull/681
[#680]: https://github.com/jerus-org/mockd/pull/680
[#682]: https://github.com/jerus-org/mockd/pull/682
[#683]: https://github.com/jerus-org/mockd/pull/683
[#684]: https://github.com/jerus-org/mockd/pull/684
[#686]: https://github.com/jerus-org/mockd/pull/686
[#685]: https://github.com/jerus-org/mockd/pull/685
[#687]: https://github.com/jerus-org/mockd/pull/687
[#688]: https://github.com/jerus-org/mockd/pull/688
[#689]: https://github.com/jerus-org/mockd/pull/689
[#690]: https://github.com/jerus-org/mockd/pull/690
[#691]: https://github.com/jerus-org/mockd/pull/691
[#692]: https://github.com/jerus-org/mockd/pull/692
[#693]: https://github.com/jerus-org/mockd/pull/693
[#694]: https://github.com/jerus-org/mockd/pull/694
[#695]: https://github.com/jerus-org/mockd/pull/695
[#696]: https://github.com/jerus-org/mockd/pull/696
[#697]: https://github.com/jerus-org/mockd/pull/697
[#698]: https://github.com/jerus-org/mockd/pull/698
[#699]: https://github.com/jerus-org/mockd/pull/699
[#700]: https://github.com/jerus-org/mockd/pull/700
[#701]: https://github.com/jerus-org/mockd/pull/701
[#702]: https://github.com/jerus-org/mockd/pull/702
[#703]: https://github.com/jerus-org/mockd/pull/703
[#704]: https://github.com/jerus-org/mockd/pull/704
[#706]: https://github.com/jerus-org/mockd/pull/706
[#707]: https://github.com/jerus-org/mockd/pull/707
[#708]: https://github.com/jerus-org/mockd/pull/708
[#709]: https://github.com/jerus-org/mockd/pull/709
[#710]: https://github.com/jerus-org/mockd/pull/710
[#711]: https://github.com/jerus-org/mockd/pull/711
[#712]: https://github.com/jerus-org/mockd/pull/712
[#713]: https://github.com/jerus-org/mockd/pull/713
[#715]: https://github.com/jerus-org/mockd/pull/715
[#714]: https://github.com/jerus-org/mockd/pull/714
[#716]: https://github.com/jerus-org/mockd/pull/716
[#717]: https://github.com/jerus-org/mockd/pull/717
[#718]: https://github.com/jerus-org/mockd/pull/718
[#719]: https://github.com/jerus-org/mockd/pull/719
[#721]: https://github.com/jerus-org/mockd/pull/721
[#720]: https://github.com/jerus-org/mockd/pull/720
[#722]: https://github.com/jerus-org/mockd/pull/722
[#723]: https://github.com/jerus-org/mockd/pull/723
[#724]: https://github.com/jerus-org/mockd/pull/724
[#725]: https://github.com/jerus-org/mockd/pull/725
[#726]: https://github.com/jerus-org/mockd/pull/726
[#727]: https://github.com/jerus-org/mockd/pull/727
[#728]: https://github.com/jerus-org/mockd/pull/728
[#729]: https://github.com/jerus-org/mockd/pull/729
[#730]: https://github.com/jerus-org/mockd/pull/730
[#731]: https://github.com/jerus-org/mockd/pull/731
[#732]: https://github.com/jerus-org/mockd/pull/732
[#733]: https://github.com/jerus-org/mockd/pull/733
[#734]: https://github.com/jerus-org/mockd/pull/734
[#735]: https://github.com/jerus-org/mockd/pull/735
[#736]: https://github.com/jerus-org/mockd/pull/736
[#737]: https://github.com/jerus-org/mockd/pull/737
[#739]: https://github.com/jerus-org/mockd/pull/739
[#740]: https://github.com/jerus-org/mockd/pull/740
[#741]: https://github.com/jerus-org/mockd/pull/741
[#742]: https://github.com/jerus-org/mockd/pull/742
[#743]: https://github.com/jerus-org/mockd/pull/743
[#744]: https://github.com/jerus-org/mockd/pull/744
[#745]: https://github.com/jerus-org/mockd/pull/745
[#746]: https://github.com/jerus-org/mockd/pull/746
[#747]: https://github.com/jerus-org/mockd/pull/747
[#748]: https://github.com/jerus-org/mockd/pull/748
[#749]: https://github.com/jerus-org/mockd/pull/749
[#750]: https://github.com/jerus-org/mockd/pull/750
[#751]: https://github.com/jerus-org/mockd/pull/751
[#753]: https://github.com/jerus-org/mockd/pull/753
[#754]: https://github.com/jerus-org/mockd/pull/754
[#755]: https://github.com/jerus-org/mockd/pull/755
[#756]: https://github.com/jerus-org/mockd/pull/756
[#757]: https://github.com/jerus-org/mockd/pull/757
[#758]: https://github.com/jerus-org/mockd/pull/758
[#759]: https://github.com/jerus-org/mockd/pull/759
[#762]: https://github.com/jerus-org/mockd/pull/762
[#764]: https://github.com/jerus-org/mockd/pull/764
[#763]: https://github.com/jerus-org/mockd/pull/763
[#766]: https://github.com/jerus-org/mockd/pull/766
[#767]: https://github.com/jerus-org/mockd/pull/767
[#768]: https://github.com/jerus-org/mockd/pull/768
[#769]: https://github.com/jerus-org/mockd/pull/769
[#770]: https://github.com/jerus-org/mockd/pull/770
[#773]: https://github.com/jerus-org/mockd/pull/773
[#772]: https://github.com/jerus-org/mockd/pull/772
[#774]: https://github.com/jerus-org/mockd/pull/774
[#775]: https://github.com/jerus-org/mockd/pull/775
[#776]: https://github.com/jerus-org/mockd/pull/776
[#777]: https://github.com/jerus-org/mockd/pull/777
[#778]: https://github.com/jerus-org/mockd/pull/778
[#779]: https://github.com/jerus-org/mockd/pull/779
[#780]: https://github.com/jerus-org/mockd/pull/780
[#781]: https://github.com/jerus-org/mockd/pull/781
[#782]: https://github.com/jerus-org/mockd/pull/782
[#783]: https://github.com/jerus-org/mockd/pull/783
[#784]: https://github.com/jerus-org/mockd/pull/784
[#785]: https://github.com/jerus-org/mockd/pull/785
[#786]: https://github.com/jerus-org/mockd/pull/786
[#787]: https://github.com/jerus-org/mockd/pull/787
[#789]: https://github.com/jerus-org/mockd/pull/789
[#788]: https://github.com/jerus-org/mockd/pull/788
[#790]: https://github.com/jerus-org/mockd/pull/790
[#791]: https://github.com/jerus-org/mockd/pull/791
[#794]: https://github.com/jerus-org/mockd/pull/794
[#792]: https://github.com/jerus-org/mockd/pull/792
[#793]: https://github.com/jerus-org/mockd/pull/793
[#795]: https://github.com/jerus-org/mockd/pull/795
[#798]: https://github.com/jerus-org/mockd/pull/798
[#796]: https://github.com/jerus-org/mockd/pull/796
[#797]: https://github.com/jerus-org/mockd/pull/797
[#799]: https://github.com/jerus-org/mockd/pull/799
[#800]: https://github.com/jerus-org/mockd/pull/800
[#801]: https://github.com/jerus-org/mockd/pull/801
[#804]: https://github.com/jerus-org/mockd/pull/804
[#803]: https://github.com/jerus-org/mockd/pull/803
[#807]: https://github.com/jerus-org/mockd/pull/807
[#802]: https://github.com/jerus-org/mockd/pull/802
[#805]: https://github.com/jerus-org/mockd/pull/805
[#806]: https://github.com/jerus-org/mockd/pull/806
[#808]: https://github.com/jerus-org/mockd/pull/808
[#809]: https://github.com/jerus-org/mockd/pull/809
[#810]: https://github.com/jerus-org/mockd/pull/810
[#811]: https://github.com/jerus-org/mockd/pull/811
[#814]: https://github.com/jerus-org/mockd/pull/814
[#812]: https://github.com/jerus-org/mockd/pull/812
[#813]: https://github.com/jerus-org/mockd/pull/813
[#815]: https://github.com/jerus-org/mockd/pull/815
[#816]: https://github.com/jerus-org/mockd/pull/816
[#817]: https://github.com/jerus-org/mockd/pull/817
[#818]: https://github.com/jerus-org/mockd/pull/818
[#819]: https://github.com/jerus-org/mockd/pull/819
[#824]: https://github.com/jerus-org/mockd/pull/824
[#823]: https://github.com/jerus-org/mockd/pull/823
[#825]: https://github.com/jerus-org/mockd/pull/825
[#827]: https://github.com/jerus-org/mockd/pull/827
[#828]: https://github.com/jerus-org/mockd/pull/828
[#820]: https://github.com/jerus-org/mockd/pull/820
[#829]: https://github.com/jerus-org/mockd/pull/829
[#830]: https://github.com/jerus-org/mockd/pull/830
[#831]: https://github.com/jerus-org/mockd/pull/831
[#834]: https://github.com/jerus-org/mockd/pull/834
[#839]: https://github.com/jerus-org/mockd/pull/839
[#843]: https://github.com/jerus-org/mockd/pull/843
[#841]: https://github.com/jerus-org/mockd/pull/841
[#844]: https://github.com/jerus-org/mockd/pull/844
[#845]: https://github.com/jerus-org/mockd/pull/845
[#846]: https://github.com/jerus-org/mockd/pull/846
[#849]: https://github.com/jerus-org/mockd/pull/849
[#847]: https://github.com/jerus-org/mockd/pull/847
[#848]: https://github.com/jerus-org/mockd/pull/848
[#850]: https://github.com/jerus-org/mockd/pull/850
[#853]: https://github.com/jerus-org/mockd/pull/853
[#854]: https://github.com/jerus-org/mockd/pull/854
[Unreleased]: https://github.com/jerus-org/mockd/compare/v0.6.0...HEAD
[0.6.0]: https://github.com/jerus-org/mockd/compare/v0.5.4...v0.6.0
[0.5.4]: https://github.com/jerus-org/mockd/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/jerus-org/mockd/compare/v0.5.2...v0.5.3
[0.5.2]: https://github.com/jerus-org/mockd/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/jerus-org/mockd/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/jerus-org/mockd/compare/v0.4.56...v0.5.0
[0.4.56]: https://github.com/jerus-org/mockd/compare/v0.4.55...v0.4.56
[0.4.55]: https://github.com/jerus-org/mockd/compare/v0.4.54...v0.4.55
[0.4.54]: https://github.com/jerus-org/mockd/compare/v0.4.53...v0.4.54
[0.4.53]: https://github.com/jerus-org/mockd/compare/v0.4.52...v0.4.53
[0.4.52]: https://github.com/jerus-org/mockd/compare/v0.4.51...v0.4.52
[0.4.51]: https://github.com/jerus-org/mockd/compare/v0.4.50...v0.4.51
[0.4.50]: https://github.com/jerus-org/mockd/compare/v0.4.49...v0.4.50
[0.4.49]: https://github.com/jerus-org/mockd/compare/v0.4.48...v0.4.49
[0.4.48]: https://github.com/jerus-org/mockd/compare/v0.4.47...v0.4.48
[0.4.47]: https://github.com/jerus-org/mockd/compare/v0.4.46...v0.4.47
[0.4.46]: https://github.com/jerus-org/mockd/compare/v0.4.45...v0.4.46
[0.4.45]: https://github.com/jerus-org/mockd/compare/v0.4.44...v0.4.45
[0.4.44]: https://github.com/jerus-org/mockd/compare/v0.4.43...v0.4.44
[0.4.43]: https://github.com/jerus-org/mockd/compare/v0.4.42...v0.4.43
[0.4.42]: https://github.com/jerus-org/mockd/compare/v0.4.41...v0.4.42
[0.4.41]: https://github.com/jerus-org/mockd/compare/v0.4.40...v0.4.41
[0.4.40]: https://github.com/jerus-org/mockd/compare/v0.4.39...v0.4.40
[0.4.39]: https://github.com/jerus-org/mockd/compare/v0.4.38...v0.4.39
[0.4.38]: https://github.com/jerus-org/mockd/compare/v0.4.37...v0.4.38
[0.4.37]: https://github.com/jerus-org/mockd/compare/v0.4.36...v0.4.37
[0.4.36]: https://github.com/jerus-org/mockd/compare/v0.4.35...v0.4.36
[0.4.35]: https://github.com/jerus-org/mockd/compare/v0.4.34...v0.4.35
[0.4.34]: https://github.com/jerus-org/mockd/compare/v0.4.33...v0.4.34
[0.4.33]: https://github.com/jerus-org/mockd/compare/v0.4.32...v0.4.33
[0.4.32]: https://github.com/jerus-org/mockd/compare/v0.4.31...v0.4.32
[0.4.31]: https://github.com/jerus-org/mockd/compare/v0.4.30...v0.4.31
[0.4.30]: https://github.com/jerus-org/mockd/compare/v0.4.29...v0.4.30
[0.4.29]: https://github.com/jerus-org/mockd/compare/v0.4.28...v0.4.29
[0.4.28]: https://github.com/jerus-org/mockd/compare/v0.4.27...v0.4.28
[0.4.27]: https://github.com/jerus-org/mockd/compare/v0.4.26...v0.4.27
[0.4.26]: https://github.com/jerus-org/mockd/compare/v0.4.25...v0.4.26
[0.4.25]: https://github.com/jerus-org/mockd/compare/v0.4.24...v0.4.25
[0.4.24]: https://github.com/jerus-org/mockd/compare/v0.4.23...v0.4.24
[0.4.23]: https://github.com/jerus-org/mockd/compare/v0.4.22...v0.4.23
[0.4.22]: https://github.com/jerus-org/mockd/compare/v0.4.21...v0.4.22
[0.4.21]: https://github.com/jerus-org/mockd/compare/v0.4.20...v0.4.21
[0.4.20]: https://github.com/jerus-org/mockd/compare/v0.4.19...v0.4.20
[0.4.19]: https://github.com/jerus-org/mockd/compare/v0.4.18...v0.4.19
[0.4.18]: https://github.com/jerus-org/mockd/compare/v0.4.17...v0.4.18
[0.4.17]: https://github.com/jerus-org/mockd/compare/v0.4.16...v0.4.17
[0.4.16]: https://github.com/jerus-org/mockd/compare/v0.4.15...v0.4.16
[0.4.15]: https://github.com/jerus-org/mockd/compare/v0.4.14...v0.4.15
[0.4.14]: https://github.com/jerus-org/mockd/compare/v0.4.13...v0.4.14
[0.4.13]: https://github.com/jerus-org/mockd/compare/v0.4.12...v0.4.13
[0.4.12]: https://github.com/jerus-org/mockd/compare/v0.4.11...v0.4.12
[0.4.11]: https://github.com/jerus-org/mockd/compare/v0.4.10...v0.4.11
[0.4.10]: https://github.com/jerus-org/mockd/compare/v0.4.9...v0.4.10
[0.4.9]: https://github.com/jerus-org/mockd/compare/v0.4.8...v0.4.9
[0.4.8]: https://github.com/jerus-org/mockd/compare/v0.4.7...v0.4.8
[0.4.7]: https://github.com/jerus-org/mockd/compare/v0.4.6...v0.4.7
[0.4.6]: https://github.com/jerus-org/mockd/compare/v0.4.5...v0.4.6
[0.4.5]: https://github.com/jerus-org/mockd/compare/v0.4.4...v0.4.5
[0.4.4]: https://github.com/jerus-org/mockd/compare/v0.4.3...v0.4.4
[0.4.3]: https://github.com/jerus-org/mockd/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/jerus-org/mockd/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/jerus-org/mockd/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/jerus-org/mockd/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/jerus-org/mockd/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/jerus-org/mockd/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/jerus-org/mockd/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/jerus-org/mockd/releases/tag/v0.1.0
