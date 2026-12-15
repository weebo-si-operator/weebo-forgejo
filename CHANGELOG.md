# Changelog
All notable changes to this project will be documented in this file. See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.

- - -
## [v0.13.1](https://github.com/weebo-si-operator/weebo-forgejo/compare/bfd703cf19d0b951e6c2532664db9d5f4984335f..v0.13.1) - 2026-12-15
#### Bug Fixes
- (**image**) core-runtime of 2026-12-14, glibc findings accepted - ([ae33d26](https://github.com/weebo-si-operator/weebo-forgejo/commit/ae33d26ccf2e6523651aac53cd8b7777b0739147)) - Max Batleforc, Claude Opus 5.5
#### Build system
- (**deps**) ssh-key 0.7, drop the RUSTSEC-2026-0620 exception - ([bfd703c](https://github.com/weebo-si-operator/weebo-forgejo/commit/bfd703cf19d0b951e6c2532664db9d5f4984335f)) - Max Batleforc, Claude Opus 5.5

- - -

## [v0.13.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/99075d97d8e8bb5c366b518ed11676ce71fc6739..v0.13.0) - 2026-12-07
#### Bug Fixes
- (**deps**) move off the yanked pin-project-lite 0.2.18 and sha2 0.11.2 - ([da7d891](https://github.com/weebo-si-operator/weebo-forgejo/commit/da7d891cd51b21085a47839eb1a84fac3c246f3b)) - Max Batleforc, Claude Opus 5.5
- (**image**) core-runtime of 2026-12-02, drop the pam-libs exception - ([99075d9](https://github.com/weebo-si-operator/weebo-forgejo/commit/99075d97d8e8bb5c366b518ed11676ce71fc6739)) - Max Batleforc, Claude Opus 5.5
#### Build system
- ![BREAKING](https://img.shields.io/badge/BREAKING-red) (**deps**) move to weebo-operator-kit v0.38.0 - ([8d98f93](https://github.com/weebo-si-operator/weebo-forgejo/commit/8d98f93e95f9f5bb7d23e4723a4f38c25cabd37a)) - Max Batleforc, Claude Opus 5.5
#### Miscellaneous Chores
- (**audit**) extend the RUSTSEC-2026-0620 exception to 2026-12-12 - ([a21b6df](https://github.com/weebo-si-operator/weebo-forgejo/commit/a21b6df5b20f9c1afa3514bf14251ca3a3a5b4f0)) - Max Batleforc, Claude Opus 5.5

- - -

## [v0.12.1](https://github.com/weebo-si-operator/weebo-forgejo/compare/0c74a0c1cea82f65a8d09ed6a96d6dc0aaff98a8..v0.12.1) - 2026-11-29
#### Bug Fixes
- (**image**) newer core-runtime base, dated exception for pam-libs CVE-2026-137898 - ([0c74a0c](https://github.com/weebo-si-operator/weebo-forgejo/commit/0c74a0c1cea82f65a8d09ed6a96d6dc0aaff98a8)) - Max Batleforc, Claude Fable 5.2

- - -

## [v0.12.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/49d32ec6af24c75cac7789bc12b532d1f59c709d..v0.12.0) - 2026-11-29
#### Features
- (**policy**) organization patterns, names without case, owner required - ([8a52ae2](https://github.com/weebo-si-operator/weebo-forgejo/commit/8a52ae2680931356c8afe31911ff7f79d6f897b8)) - Max Batleforc, Claude Fable 5.2
#### Miscellaneous Chores
- (**deps**) weebo-operator-kit v0.34.0, back on a tag - ([1f984cd](https://github.com/weebo-si-operator/weebo-forgejo/commit/1f984cd9c32727cc49ef08b1616ea1bb6b59b0f5)) - Max Batleforc, Claude Fable 5.2
- (**deps**) drop unused dependencies, clear cargo warnings - ([5f9b486](https://github.com/weebo-si-operator/weebo-forgejo/commit/5f9b486811699e749dcc04bbee0f23788257ae8b)) - Max Batleforc, Claude Opus 5.5
- (**deps**) weebo-operator-kit v0.33.0 (kube 5, k8s-openapi 0.29) - ([2b9a161](https://github.com/weebo-si-operator/weebo-forgejo/commit/2b9a1610cde9d10c1d5f8c7340d6ca5e6c306522)) - Max Batleforc, Claude Opus 5.5
- (**deps**) mise upgrade - ([49d32ec](https://github.com/weebo-si-operator/weebo-forgejo/commit/49d32ec6af24c75cac7789bc12b532d1f59c709d)) - Max Batleforc, Claude Opus 5.5
- (**security**) dated exception for RUSTSEC-2026-0620, until 2026-12-05 - ([364180e](https://github.com/weebo-si-operator/weebo-forgejo/commit/364180e67b11a0f1c2585c5e835082e4711aceda)) - Max Batleforc, Claude Fable 5.2

- - -

## [v0.11.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/f39952f244293b5e2ae76650f945a533c4a3c336..v0.11.0) - 2026-11-14
#### Features
- (**chart**) networkPolicy.kind CiliumNetworkPolicy (kit v0.32.0) - ([f39952f](https://github.com/weebo-si-operator/weebo-forgejo/commit/f39952f244293b5e2ae76650f945a533c4a3c336)) - Max Batleforc, Claude Opus 5.5

- - -

## [v0.10.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/7f36144732080e11331ace51f2213f9ee9aa2966..v0.10.0) - 2026-11-13
#### Features
- (**vault**) {name} captures in pathGrants (kit v0.31.0) - ([d37eec0](https://github.com/weebo-si-operator/weebo-forgejo/commit/d37eec0f0d0f9e2d89dd35a4610d3b76f40c38fa)) - Max Batleforc, Claude Opus 5.5
#### Bug Fixes
- (**image**) core-runtime base with libgcc 16.2.1-3.2 - ([7f36144](https://github.com/weebo-si-operator/weebo-forgejo/commit/7f36144732080e11331ace51f2213f9ee9aa2966)) - Max Batleforc, Claude Opus 5.5

- - -

## [v0.9.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/3a98d57da6b5839e44dda983d5d0473dff6738f0..v0.9.0) - 2026-11-06
#### Features
- (**vault**) additional mounts in other Vault namespaces (kit v0.29.0) - ([3a98d57](https://github.com/weebo-si-operator/weebo-forgejo/commit/3a98d57da6b5839e44dda983d5d0473dff6738f0)) - Max Batleforc, Claude Opus 5.5

- - -

## [v0.8.2](https://github.com/weebo-si-operator/weebo-forgejo/compare/42564402e8cb602324fe18d274c6e69278ac3b2b..v0.8.2) - 2026-11-06
#### Continuous Integration
- accept CVE-2026-84243 (glibc of the core runtime) until 2026-12-06 - ([4256440](https://github.com/weebo-si-operator/weebo-forgejo/commit/42564402e8cb602324fe18d274c6e69278ac3b2b)) - Max Batleforc, Claude Opus 5.5

- - -

## [v0.8.1](https://github.com/weebo-si-operator/weebo-forgejo/compare/c6398976470ebc3d0d7393ebc1c336993fb2970c..v0.8.1) - 2026-11-06
#### Miscellaneous Chores
- (**deps**) weebo-operator-kit v0.28.1 - ([c639897](https://github.com/weebo-si-operator/weebo-forgejo/commit/c6398976470ebc3d0d7393ebc1c336993fb2970c)) - Max Batleforc, Claude Opus 5.5

- - -

## [v0.8.0](https://github.com/batleforc/weebo-forgejo/compare/6ad5b68496fa40b1920419207b389d4a2038a947..v0.8.0) - 2026-11-06
#### Features
- (**vault**) additionalMounts, secretTargets on another KV mount (kit v0.27.0) - ([6ad5b68](https://github.com/batleforc/weebo-forgejo/commit/6ad5b68496fa40b1920419207b389d4a2038a947)) - Max Batleforc, Claude Opus 5.5
#### Continuous Integration
- move to the weebo-si-operator GitHub org - ([ffa743d](https://github.com/batleforc/weebo-forgejo/commit/ffa743deb45ac011e995647513fb436e0863ce1d)) - Max Batleforc, Claude Opus 5.5

- - -

## [v0.7.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/90d3c6e964cc93c91db4ac77c9cc71761291174f..v0.7.0) - 2026-10-22
#### Features
- kit v0.24.0, Git remotes, webhooks and Vault drawn in the CRD IDE (#24) - ([90d3c6e](https://github.com/weebo-si-operator/weebo-forgejo/commit/90d3c6e964cc93c91db4ac77c9cc71761291174f)) - Maxime, Claude Opus 5.5 (1M context)

- - -

## [v0.6.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/41e5bf501a5fd14a459d397315a1f6cc5156b342..v0.6.0) - 2026-10-22
#### Features
- kit v0.23.0, the CRD IDE in the docs (#23) - ([41e5bf5](https://github.com/weebo-si-operator/weebo-forgejo/commit/41e5bf501a5fd14a459d397315a1f6cc5156b342)) - Maxime, Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context)

- - -

## [v0.5.6](https://github.com/weebo-si-operator/weebo-forgejo/compare/2b219f41fa1a5f93174731045858a55b6329c5e8..v0.5.6) - 2026-10-21
#### Bug Fixes
- weebo-good-practice review: house lints, bounded I/O, typed errors (#22) - ([2b219f4](https://github.com/weebo-si-operator/weebo-forgejo/commit/2b219f41fa1a5f93174731045858a55b6329c5e8)) - Maxime, Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context)

- - -

## [v0.5.5](https://github.com/weebo-si-operator/weebo-forgejo/compare/e5271f24f5d1878e1dbd04d703051d9f2d1f7b22..v0.5.5) - 2026-10-21
#### Miscellaneous Chores
- (**kit**) weebo-operator-kit v0.22.1 (#21) - ([e5271f2](https://github.com/weebo-si-operator/weebo-forgejo/commit/e5271f24f5d1878e1dbd04d703051d9f2d1f7b22)) - Maxime, Claude Opus 5.5 (1M context)

- - -

## [v0.5.4](https://github.com/weebo-si-operator/weebo-forgejo/compare/61c27fac56f17d363843b7ce2bb5ec0275e006f8..v0.5.4) - 2026-10-19
#### Miscellaneous Chores
- (**kit**) weebo-operator-kit v0.21.0, kit's without_selector instead of unselected (#20) - ([61c27fa](https://github.com/weebo-si-operator/weebo-forgejo/commit/61c27fac56f17d363843b7ce2bb5ec0275e006f8)) - Maxime, Claude Opus 5.5 (1M context)

- - -

## [v0.5.3](https://github.com/weebo-si-operator/weebo-forgejo/compare/52eb7df8342ec29ff495639ab2a87fc2d53ca3b9..v0.5.3) - 2026-10-19
#### Refactoring
- (**controller**) the kit's shared watches instead of forgejo's own (#19) - ([85e6353](https://github.com/weebo-si-operator/weebo-forgejo/commit/85e63537f14c67bf82f4de17b7c0772df3918081)) - Maxime, Claude Opus 5.5 (1M context)
#### Miscellaneous Chores
- (**kit**) weebo-operator-kit v0.20.0 (#18) - ([52eb7df](https://github.com/weebo-si-operator/weebo-forgejo/commit/52eb7df8342ec29ff495639ab2a87fc2d53ca3b9)) - Maxime, Claude Opus 5.5 (1M context)

- - -

## [v0.5.2](https://github.com/weebo-si-operator/weebo-forgejo/compare/0e999066739bea1c1d53ad2893895dfb0034ab8e..v0.5.2) - 2026-10-19
#### Miscellaneous Chores
- (**kit**) weebo-operator-kit v0.19.1, nested CRD fields in the reference (#17) - ([0e99906](https://github.com/weebo-si-operator/weebo-forgejo/commit/0e999066739bea1c1d53ad2893895dfb0034ab8e)) - Maxime, Claude Opus 5.5 (1M context)

- - -

## [v0.5.1](https://github.com/weebo-si-operator/weebo-forgejo/compare/54ad39145e041bf993c09d0db459773d5dbc35b9..v0.5.1) - 2026-10-19
#### Performance Improvements
- shared watches and store reads instead of a LIST per reconcile; kit v0.18.2, 4 tokio workers (#16) - ([54ad391](https://github.com/weebo-si-operator/weebo-forgejo/commit/54ad39145e041bf993c09d0db459773d5dbc35b9)) - Maxime, Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context)

- - -

## [v0.5.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/00187c504a9ece794d635dc9d36bd25216a0ec70..v0.5.0) - 2026-10-19
#### Features
- write only what differs in Forgejo (kit v0.18.1, weebo-si RFC 0003) (#15) - ([00187c5](https://github.com/weebo-si-operator/weebo-forgejo/commit/00187c504a9ece794d635dc9d36bd25216a0ec70)) - Maxime, Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context), Claude Opus 5.5 (1M context)

- - -

## [v0.4.1](https://github.com/weebo-si-operator/weebo-forgejo/compare/0ef9ac3af7f15eb4cbab1667b113ebbd9f1ad4bb..v0.4.1) - 2026-10-15
#### Bug Fixes
- (**admission**) check a renamed owner's current login before keeping its credentials (#13) - ([0ef9ac3](https://github.com/weebo-si-operator/weebo-forgejo/commit/0ef9ac3af7f15eb4cbab1667b113ebbd9f1ad4bb)) - Maxime, Claude Opus 5.5
- (**deps**) kit v0.16.0 (#14) - ([7c3ad79](https://github.com/weebo-si-operator/weebo-forgejo/commit/7c3ad79334c6789c495c516644271da334a5d0f6)) - Maxime, Claude Opus 5.5

- - -

## [v0.4.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/db9d2d99e6fab44fe2265a320fc5ce2adbd07460..v0.4.0) - 2026-10-14
#### Features
- ![BREAKING](https://img.shields.io/badge/BREAKING-red) vault path grants on the ForgejoInstance, kit v0.15.0 (#11) - ([db9d2d9](https://github.com/weebo-si-operator/weebo-forgejo/commit/db9d2d99e6fab44fe2265a320fc5ce2adbd07460)) - Maxime, Claude Opus 5.5
#### Bug Fixes
- (**deps**) rustls 0.23.46 (RUSTSEC-2026-0346..0349) (#12) - ([6dceaea](https://github.com/weebo-si-operator/weebo-forgejo/commit/6dceaead934849be6c958e988114f4cbf931e9e0)) - Maxime, Claude Opus 5.5

- - -

## [v0.3.2](https://github.com/weebo-si-operator/weebo-forgejo/compare/62df9f72f5d82f50a6dc05dbb502d85c9f6c6ec1..v0.3.2) - 2026-10-13
#### Bug Fixes
- (**admission**) revoke OAuth2 applications and SSH keys of new site admins, kit v0.14.1 (#10) - ([62df9f7](https://github.com/weebo-si-operator/weebo-forgejo/commit/62df9f72f5d82f50a6dc05dbb502d85c9f6c6ec1)) - Maxime, Claude Opus 5.5

- - -

## [v0.3.1](https://github.com/weebo-si-operator/weebo-forgejo/compare/4d39018a99c19ff3c5d28f18a1d5b22474f7f171..v0.3.1) - 2026-10-13
#### Bug Fixes
- (**e2e**) the upgrade test's old release allows cross-namespace references (#9) - ([4d39018](https://github.com/weebo-si-operator/weebo-forgejo/commit/4d39018a99c19ff3c5d28f18a1d5b22474f7f171)) - Maxime, Claude Opus 5.5

- - -

## [v0.3.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/6d2240643d366baae7022ca5eb9b468e5f226d60..v0.3.0) - 2026-10-13
#### Bug Fixes
- (**ci**) run the e2e gate on tag pushes; kit v0.13.0, amd64-only images (#7) - ([6d22406](https://github.com/weebo-si-operator/weebo-forgejo/commit/6d2240643d366baae7022ca5eb9b468e5f226d60)) - Maxime, Claude Opus 5.5, Claude Opus 5.5, Claude Opus 5.5
- ![BREAKING](https://img.shields.io/badge/BREAKING-red) review fixes of 2026-10-13, weebo-operator-kit v0.14.0 (#8) - ([70365b7](https://github.com/weebo-si-operator/weebo-forgejo/commit/70365b704aa15c06dbc9cecb601d595376faef87)) - Maxime, Claude Opus 5.5

- - -

## [v0.2.2](https://github.com/weebo-si-operator/weebo-forgejo/compare/fe0261f737c039a55a42091d1b8d2b39a2fa0022..v0.2.2) - 2026-10-13
#### Miscellaneous Chores
- (**kit**) weebo-operator-kit v0.12.1 (#6) - ([fe0261f](https://github.com/weebo-si-operator/weebo-forgejo/commit/fe0261f737c039a55a42091d1b8d2b39a2fa0022)) - Maxime, Claude Opus 5.5

- - -

## [v0.2.1](https://github.com/weebo-si-operator/weebo-forgejo/compare/365c3b6f8d88f5427339f9c6fe524b92e5278007..v0.2.1) - 2026-10-13
#### Continuous Integration
- publish through the kit's workflow; Debian 13 and Hummingbird images (kit v0.11.0) (#5) - ([365c3b6](https://github.com/weebo-si-operator/weebo-forgejo/commit/365c3b6f8d88f5427339f9c6fe524b92e5278007)) - Maxime, Claude Opus 5.5, Claude Opus 5.5, Claude Opus 5.5

- - -

## [v0.2.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/14a2913c29f528ebb3a04fd1fd140c0698ee6f09..v0.2.0) - 2026-10-12
#### Features
- ![BREAKING](https://img.shields.io/badge/BREAKING-red) namespaced identities, ForgejoLocalInstance and watch scope (kit v0.10.1) (#4) - ([d160600](https://github.com/weebo-si-operator/weebo-forgejo/commit/d160600ab4106d02a9a5bebb730272eda28931e9)) - Maxime, Claude Opus 5.5, Claude Opus 5.5, Claude Opus 5.5, Claude Opus 5.5, Claude Opus 5.5
- Ajout des templates de projet - ([14a2913](https://github.com/weebo-si-operator/weebo-forgejo/commit/14a2913c29f528ebb3a04fd1fd140c0698ee6f09)) - Max Batleforc

- - -

## [v0.1.0](https://github.com/weebo-si-operator/weebo-forgejo/compare/1d177d4ccf1eb089008f8418e667633fcc833051..v0.1.0) - 2026-10-11
#### Features
- build on weebo-operator-kit v0.9.0 (library chart, shared tasks, reusable CI) (#2) - ([81addeb](https://github.com/weebo-si-operator/weebo-forgejo/commit/81addebe9d97bc8ce0212a0573787c0077a7a911)) - Maxime
- build on weebo-operator-kit v0.7.0 - ([d663f8c](https://github.com/weebo-si-operator/weebo-forgejo/commit/d663f8c10c5c0b50cd7df2706690fe95a8e68fb3)) - Max Batleforc, Claude Opus 5.5
- announce every error and state change as an Event (kit v0.4.0) - ([c74d0dd](https://github.com/weebo-si-operator/weebo-forgejo/commit/c74d0dd86f0c68b5c5fb3887fe45fadc19deb142)) - Max Batleforc, Claude Opus 5.5
- production hardening from the prod-readiness review - ([f1068da](https://github.com/weebo-si-operator/weebo-forgejo/commit/f1068da4205bc91d8fc1cf3bc83cf1d32313c371)) - Max Batleforc, Claude Opus 5.5
- enhance the doc - ([368d252](https://github.com/weebo-si-operator/weebo-forgejo/commit/368d252e3baf26fee9a77d2a6c159aa926768359)) - Max Batleforc
- deploy doc - ([56ef958](https://github.com/weebo-si-operator/weebo-forgejo/commit/56ef95801f80a8efe412d9b073ede6723693b705)) - Max Batleforc
- wip - ([1e12a77](https://github.com/weebo-si-operator/weebo-forgejo/commit/1e12a77d2231083fe0a382cb0385867663b7abdf)) - Max Batleforc
- Review code and fix output message - ([86ae553](https://github.com/weebo-si-operator/weebo-forgejo/commit/86ae553696634d62786d878dfd24d1f59924d158)) - Max Batleforc
- weebo-forgejo operator, milestones M0 to M5 - ([e956049](https://github.com/weebo-si-operator/weebo-forgejo/commit/e9560491103d1ca775194ef57e05bebe0dbb5c2f)) - Max Batleforc, Claude Opus 5.5 (1M context)
#### Bug Fixes
- (**metrics**) gateway metrics exported without a doubled suffix - ([e2adf31](https://github.com/weebo-si-operator/weebo-forgejo/commit/e2adf314e10b72b80bd6f1e22bf26c406ab0f28d)) - Max Batleforc, Claude Opus 5.5
- address full-codebase review findings - ([95faa2d](https://github.com/weebo-si-operator/weebo-forgejo/commit/95faa2d691d50055e9b5c82393ec5350c418d571)) - Max Batleforc, Claude Opus 5.5 (1M context)
- repository-limited token scopes and e2e/audit findings from first CI run - ([1804515](https://github.com/weebo-si-operator/weebo-forgejo/commit/180451574a0c5b5c75486390b6a991f8e5ed7b61)) - Max Batleforc, Claude Opus 5.5 (1M context)
#### Documentation
- (**perf**) resource budget measured on 2026-10-11 (#1) - ([0358491](https://github.com/weebo-si-operator/weebo-forgejo/commit/03584915e5c0f7f92b1695bcb2b3c9e515e3ce27)) - github-actions[bot], github-actions[bot]
#### Tests
- (**perf**) coverage reports the resource budget instead of enforcing it - ([e2644e1](https://github.com/weebo-si-operator/weebo-forgejo/commit/e2644e1cc657de710542d886afdbec6d85da5981)) - Max Batleforc, Claude Opus 5.5
- (**perf**) resource budget of the operator (kit v0.5.0) - ([39572cc](https://github.com/weebo-si-operator/weebo-forgejo/commit/39572cc929f012d4d00962f9715e8b7343f438b2)) - Max Batleforc, Claude Opus 5.5
- end-to-end coverage of every feature, 85% line gate in CI - ([da45034](https://github.com/weebo-si-operator/weebo-forgejo/commit/da450349e8115c26cd7ca6a134e379074b964276)) - Max Batleforc, Claude Opus 5.5 (1M context)
#### Build system
- depend on weebo-operator-kit v0.1.0 from git - ([81e63ad](https://github.com/weebo-si-operator/weebo-forgejo/commit/81e63ad9777e1162eee564cd08766ac8621b403d)) - Max Batleforc, Claude Opus 5.5
- provide vault through mise.toml for the real-Vault live test - ([2a68d0f](https://github.com/weebo-si-operator/weebo-forgejo/commit/2a68d0f117c7ba5d0e8af7b884792c37bffaa6a0)) - Max Batleforc, Claude Opus 5.5 (1M context)
#### Continuous Integration
- (**perf**) measure the resource budget every week (kit v0.8.0) - ([3c54fbf](https://github.com/weebo-si-operator/weebo-forgejo/commit/3c54fbf4dcb0768a95fb811a2f890368fdac1a5f)) - Max Batleforc, Claude Opus 5.5
#### Refactoring
- build on the kit's application skeleton (kit v0.6.0) - ([07ecb1b](https://github.com/weebo-si-operator/weebo-forgejo/commit/07ecb1bfa0cdc8f97b0ea48b469f3010a74f1da4)) - Max Batleforc, Claude Opus 5.5
- hexagonal clean-up and move shared plumbing to weebo-operator-kit - ([ada7678](https://github.com/weebo-si-operator/weebo-forgejo/commit/ada76780ec10dc00f550570ed58fe8815955c881)) - Max Batleforc, Claude Opus 5.5
#### Miscellaneous Chores
- stop tracking todo.md - ([3b0d0d7](https://github.com/weebo-si-operator/weebo-forgejo/commit/3b0d0d745eb1f0d56f48734ee0c4f125b30f35d5)) - Max Batleforc, Claude Opus 5.5

- - -

Changelog generated by [cocogitto](https://github.com/cocogitto/cocogitto).
