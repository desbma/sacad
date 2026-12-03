# Changelog

## 3.0.6 - 2026-12-03

### <!-- 01 -->💡 Features

- http: Limit retries for timed out requests ([e714fbe](https://github.com/desbma/sacad/commit/e714fbeb79ebea0b901c512b526faaab2a39c293) by desbma)
- Remove Last.fm cover source ([2c568e5](https://github.com/desbma/sacad/commit/2c568e5c39fce939d5b833a6ac439e3662a31cdd) by desbma)

### <!-- 09 -->🤖 Continuous integration

- Update actions ([7c70a74](https://github.com/desbma/sacad/commit/7c70a74e4e92022bc48edd6cd39af25330ec9d85) by desbma)

### <!-- 10 -->🧰 Miscellaneous tasks

- Update AGENTS.md ([164908d](https://github.com/desbma/sacad/commit/164908d3996d8246b8ed31e822befbf4115bc8d9) by desbma)
- Update dependencies ([afda86e](https://github.com/desbma/sacad/commit/afda86eaf6731e1370b131c823fe0d0270d51d6e) by desbma)
- Update lints ([6c99298](https://github.com/desbma/sacad/commit/6c992987072b4dff62094c997ddb1d7dd64bd107) by desbma)

______________________________________________________________________

## 3.0.5 - 2026-11-28

### <!-- 01 -->💡 Features

- recurse: Support multiple albums per directory ([f6ef0c8](https://github.com/desbma/sacad/commit/f6ef0c8dd4f151891f50ef13d400ca8607fedf9f) by desbma)
- coverartarchive: Retry on http timeouts ([cfc9b5f](https://github.com/desbma/sacad/commit/cfc9b5f6fee3c98920acf0a03532aeeb63697809) by desbma)
- http: Share clients across searches to respect rate limits ([a59857d](https://github.com/desbma/sacad/commit/a59857dcb9249f470665ed82f3bc7b6c379f5d74) by desbma)
- http: Enforce sliding window rate limits ([62b4aa3](https://github.com/desbma/sacad/commit/62b4aa3e8abe3f218d20eabb4d90054f228e3b72) by desbma)
- http: Share retry logic across all sources ([984e1ab](https://github.com/desbma/sacad/commit/984e1ab12fb742c294ed8911e0f0f77e77cbc89a) by desbma)

### <!-- 02 -->🐛 Bug fixes

- deezer: Avoid field-scoped search queries ([89f88c1](https://github.com/desbma/sacad/commit/89f88c1b8c4a77c03a743aac899437d54685aeca) by desbma)
- http: Avoid caching broken responses ([43e4463](https://github.com/desbma/sacad/commit/43e4463170cbf4cb5c269499b8d2db928922489e) by desbma)

### <!-- 09 -->🤖 Continuous integration

- Update actions ([c20a820](https://github.com/desbma/sacad/commit/c20a820e84e73e0fd342c049ed813239603b8af8) by desbma)

### <!-- 10 -->🧰 Miscellaneous tasks

- Update dependencies ([bbe655b](https://github.com/desbma/sacad/commit/bbe655b460dfdc27acf2ea34dd1285a43f195fb5) by desbma)
- Update dependencies ([c9684f5](https://github.com/desbma/sacad/commit/c9684f5aafecc9445554a749761969ea026f9740) by desbma)
- Minor cleanups ([bc0b8b6](https://github.com/desbma/sacad/commit/bc0b8b6322e448aacc322a564bbbee5b23f027f4) by desbma)
- Update fmt command ([1a7d9bd](https://github.com/desbma/sacad/commit/1a7d9bddbff2cc808fcd1bab11bd8f854241948f) by desbma)
- Update dependencies ([46e04e6](https://github.com/desbma/sacad/commit/46e04e64b2ba9050600e43d518ce7cab2336e0b7) by desbma)
- Update lints ([ff44ace](https://github.com/desbma/sacad/commit/ff44ace680040e113b86199a16f513cb6dd7ffd6) by desbma)
- Update release script ([04e7d9d](https://github.com/desbma/sacad/commit/04e7d9dc2d6f2f802cc955aaa82101e07ebd7368) by desbma)

______________________________________________________________________

## 3.0.4 - 2026-10-22

### <!-- 08 -->🏗 Build

- Pin lofty ([f58a557](https://github.com/desbma/sacad/commit/f58a557e91cd8f7d87498f2dee27a5a98a207708) by desbma)

### <!-- 10 -->🧰 Miscellaneous tasks

- Update dependencies ([67347ae](https://github.com/desbma/sacad/commit/67347aef18f6445466490c973f504d7a69d9a059) by desbma)
- Update dependencies ([635075d](https://github.com/desbma/sacad/commit/635075d94f386d24f37c074de2d2a6410cbde490) by desbma)

______________________________________________________________________

## 3.0.3 - 2026-10-02

### <!-- 01 -->💡 Features

- Improve coverartarchive error handling ([bcbe6fd](https://github.com/desbma/sacad/commit/bcbe6fd811ce264c40c1971d1ba092e1417ff965) by desbma)

### <!-- 02 -->🐛 Bug fixes

- Is_similar hamming distance ([edd6aa3](https://github.com/desbma/sacad/commit/edd6aa3e0d8452f3de0dd965b069da9f4cac47cb) by desbma)
- Aspect ratio comparison and sorting ([52f43a3](https://github.com/desbma/sacad/commit/52f43a3c1bf05bc1b8e9b12ce135f358f8066d7b) by desbma)
- Possible integer underflow ([eaa840b](https://github.com/desbma/sacad/commit/eaa840bda2a86a296c1f006535b92ce753f92037) by desbma)
- Download of smaller than expected cover ([1bcc659](https://github.com/desbma/sacad/commit/1bcc659f82c9e6e2f46f66e61faa98b34181fdf5) by desbma)
- Cover path corner cases with -p ([3595244](https://github.com/desbma/sacad/commit/35952444d1347fdbc1a1bd811dcb4085a0a22278) by desbma)
- Better handling of non-ascii chars ([dc2747a](https://github.com/desbma/sacad/commit/dc2747adfec1daec384c8a5926174e9d8fd3fdaa) by desbma)
- Escaping quotes ([d008949](https://github.com/desbma/sacad/commit/d0089494e62005538e2f8b9b3100ca1e1056d13c) by desbma)
- Better handling of non-ascii filenames ([c357141](https://github.com/desbma/sacad/commit/c3571418556f9eb1092ac5960ffc762d63af7659) by desbma)
- Embedding cover in file without tags ([bafd3ff](https://github.com/desbma/sacad/commit/bafd3fff1ac9b2ccbfc494238412ce1d58fbb311) by desbma)
- Normalization of punctuation ([654076c](https://github.com/desbma/sacad/commit/654076c94f6cbce0f6aa6e4b2a46a52456c0a930) by desbma)

### <!-- 10 -->🧰 Miscellaneous tasks

- Simplify cover tests ([611c848](https://github.com/desbma/sacad/commit/611c848c87b3f9a41a504e7933a915732147a024) by desbma)
- Fix lints ([d0d6cd9](https://github.com/desbma/sacad/commit/d0d6cd94d781958a22adba25d4c20860895409fb) by desbma)
- Fix lints ([d573517](https://github.com/desbma/sacad/commit/d57351721be911e8627249623513b0ad9b1f429a) by desbma)

______________________________________________________________________

## 3.0.2 - 2026-09-27

### <!-- 02 -->🐛 Bug fixes

- Deezer source returning no results ([259beba](https://github.com/desbma/sacad/commit/259bebae3d86ecc28019f99ae3d2c5b2573b148e) by desbma)

### <!-- 09 -->🤖 Continuous integration

- Pin gh actions versions with hash ([5af28b6](https://github.com/desbma/sacad/commit/5af28b6d7a7552e9184f43558981795f40c214db) by desbma)
- Update actions ([2117283](https://github.com/desbma/sacad/commit/211728381efa9132a32cbbf66c642be831524999) by desbma)
- Update action versions ([efd8994](https://github.com/desbma/sacad/commit/efd8994573030b70c92f927b079756fd0cf4c232) by desbma)

### <!-- 10 -->🧰 Miscellaneous tasks

- Remove pre-commit hooks ([5ec567e](https://github.com/desbma/sacad/commit/5ec567e206bd7159c576be7d1c8b968a24416dc7) by desbma)
- Update AGENTS.md ([7b91ebc](https://github.com/desbma/sacad/commit/7b91ebcd65692ff3953b5c897f037a1fe551d403) by desbma)
- Update dependencies ([cda884b](https://github.com/desbma/sacad/commit/cda884bf7be5c12d34935cbc729b621772f9a580) by desbma)
- Update lints ([e3f0512](https://github.com/desbma/sacad/commit/e3f0512aa4a9afa0e3e8ee66a1d2dc95e606f54e) by desbma)
- Update dependencies ([3a1da62](https://github.com/desbma/sacad/commit/3a1da622e0aa53ca11575b4b4f1a76e9a11f08a0) by desbma)
- Update lints ([008fcb8](https://github.com/desbma/sacad/commit/008fcb881ccce47bb6501b65471733b589f07763) by desbma)
- Bump crossbeam-epoch version ([1a12c28](https://github.com/desbma/sacad/commit/1a12c2865f08643ebf2283efbf029975a765d21f) by desbma)
- Update dependencies ([a2a64dc](https://github.com/desbma/sacad/commit/a2a64dc80e7c4c9e6575e9967a1f089984f646ce) by desbma)
- Update dependencies ([640b6af](https://github.com/desbma/sacad/commit/640b6af837f087ec808b7603cfb1940fe8241ed5) by desbma)
- Update dependencies ([af9a21b](https://github.com/desbma/sacad/commit/af9a21b70845c96b532f0de5ddc0b709d2d48c6f) by desbma)
- Update dependencies ([5f08311](https://github.com/desbma/sacad/commit/5f0831117b79583dd77c6f0cf34ef4e17f040d5e) by desbma)
- Update AGENTS.md ([5aa4a59](https://github.com/desbma/sacad/commit/5aa4a5960e29b990af13d74b6556a1325edbea0f) by desbma)
- Update lints ([a64fe00](https://github.com/desbma/sacad/commit/a64fe00feef02b7885898f4d2f171ed9ce82cf93) by desbma)

______________________________________________________________________

## 3.0.1 - 2026-04-30

### <!-- 01 -->💡 Features

- Increase cache lock retry timeout and silence initial log warnings ([15e483a](https://github.com/desbma/sacad/commit/15e483aaf744bfa572eebca57c29e1ce85dd0552) by desbma)
- itunes: Probe candidate URLs in parallel ([ac5b8b6](https://github.com/desbma/sacad/commit/ac5b8b675d9e259f4d0f73e3830cabae683e3555) by desbma)

### <!-- 10 -->🧰 Miscellaneous tasks

- Update dependencies ([7184f00](https://github.com/desbma/sacad/commit/7184f00ac3e3e2779dfbae90f5a10ad4a5f46010) by desbma)
- Lint ([9fb96aa](https://github.com/desbma/sacad/commit/9fb96aadd9f221954eb5bcfa45a3c929bb5635ac) by desbma)

______________________________________________________________________

## 3.0.0 - 2026-04-04

### <!-- 09 -->🤖 Continuous integration

- Update audit action ([ea361fc](https://github.com/desbma/sacad/commit/ea361fc5028e754b97d0db019a7b833be8d2fc1b) by desbma)

### <!-- 10 -->🧰 Miscellaneous tasks

- Fix lint ([b401811](https://github.com/desbma/sacad/commit/b401811bd997c70e8b86ed81548b5232d7a4c60e) by desbma)
- Update dependencies ([f386f53](https://github.com/desbma/sacad/commit/f386f5371fdf60750f3ff5fbd7fb874a60e21642) by desbma)
- Bug report template ([d593e26](https://github.com/desbma/sacad/commit/d593e26c720628577fad70a8025747a8019b166f) by desbma)

______________________________________________________________________

## 3.0.0.b9 - 2026-03-12

### <!-- 01 -->💡 Features

- Use separate transient caches for unit tests ([86ec086](https://github.com/desbma/sacad/commit/86ec086a7986bb03cb4452c2a8bc8d2a0b98a17f) by desbma)
- Transparently retry if cache is locked ([a36238e](https://github.com/desbma/sacad/commit/a36238e63477b69d847d8b37732867e2b8666899) by desbma)

### <!-- 04 -->📗 Documentation

- README: Minor rewording ([f72bc5a](https://github.com/desbma/sacad/commit/f72bc5a633381287120cfb2cc749ca9f87c96dd1) by desbma)
- Change misleading comment surfacing to command line help and man pages ([c1d3097](https://github.com/desbma/sacad/commit/c1d309749f4fc803cc493c9041eee8a94af4f437) by desbma)

### <!-- 10 -->🧰 Miscellaneous tasks

- Update AGENTS.md ([66b160e](https://github.com/desbma/sacad/commit/66b160e7edefd5dbfa123d3b337063feb9130ae5) by desbma)

______________________________________________________________________

## 3.0.0.b8 - 2026-02-28

### <!-- 01 -->💡 Features

- Improve command line help about verbosity ([c6f1ab1](https://github.com/desbma/sacad/commit/c6f1ab1b4e02e1bd429019e298850f57ec805972) by desbma)
- Set default log level for third party sources to error ([f5b143d](https://github.com/desbma/sacad/commit/f5b143daf7880013408cd1971cc8f6d5daaf0c44) by desbma)
- Man page & shell completion generation ([1937d6b](https://github.com/desbma/sacad/commit/1937d6becd7119cee60f7bab3d046fa1f3385a9f) by desbma)
- Generate mac binaries on release + use x86_64 instead of amd64 in naming ([1b9cbcc](https://github.com/desbma/sacad/commit/1b9cbcc30374d0dbb8730d3dfde5cf81668dcfd8) by desbma)
- Better support for various artists albums ([424d256](https://github.com/desbma/sacad/commit/424d256b5e4e9afbda2e78162e21b7192183e0fb) by desbma)
- Improve debug logging when having no results ([f523f45](https://github.com/desbma/sacad/commit/f523f453d6d264c2e6f62bd6bc726dd945a4ded0) by desbma)

### <!-- 02 -->🐛 Bug fixes

- Switch to musl toolchain for Linux binaries ([a579e5d](https://github.com/desbma/sacad/commit/a579e5dfe8aa9b114881a4eef41b45749a8b7d70) by desbma)

### <!-- 04 -->📗 Documentation

- README: Mention release binaries ([ce4f398](https://github.com/desbma/sacad/commit/ce4f3982611abb9d9187dbf0bf95188999fe5698) by desbma)

### <!-- 09 -->🤖 Continuous integration

- Remove unneeded permission for cargo audit ([66a29bd](https://github.com/desbma/sacad/commit/66a29bd09bba1ae98db832aedfb9287937569508) by desbma)
- Add msrv check ([6656bdc](https://github.com/desbma/sacad/commit/6656bdc4eafc273afdb932e58abcf62146ebfddc) by desbma)
- Compress windows binaries with 7zip ([e7bee9a](https://github.com/desbma/sacad/commit/e7bee9a10f357ca3bdce78259cfa4221439f27a9) by desbma)
- Update actions versions ([1e30962](https://github.com/desbma/sacad/commit/1e3096261fbc40cd762aaddcc3007da56521b3af) by desbma)
- Build & test on Windows & MacOS ([238d688](https://github.com/desbma/sacad/commit/238d688656f7e925d42d8393bd7764f8f3cf69fd) by desbma)
- Increase release binary compression + add zip in addition to 7zip for Windows ([81529b2](https://github.com/desbma/sacad/commit/81529b2fcc42faa39ef9162c2a738b96e8a5f0df) by desbma)
- Run apt update before any apt install ([fbe2ec9](https://github.com/desbma/sacad/commit/fbe2ec94d270a3a9a8f09100c0a14508ee59e827) by desbma)
- More coherent release archive names and formats ([eda802f](https://github.com/desbma/sacad/commit/eda802f180b93173f3e70baadbb2e2801f922161) by desbma)

### <!-- 10 -->🧰 Miscellaneous tasks

- Update dependencies ([dd4c883](https://github.com/desbma/sacad/commit/dd4c8837a052c882b6304f2f5c0cf5ac431f6d13) by desbma)
- Update AGENTS.md ([211f72f](https://github.com/desbma/sacad/commit/211f72fde5267340c1d9cc2d05a280a9d57f0a3e) by desbma)

______________________________________________________________________

## 3.0.0.b7 - 2026-01-26

### <!-- 01 -->💡 Features

- Support _album tag key ([8246e85](https://github.com/desbma/sacad/commit/8246e8595c6b1e02092dae3be72c17f434da1216) by desbma)
- Add retries for coverartarchive source ([8a61606](https://github.com/desbma/sacad/commit/8a61606d42d3f49d3ed37c8672a6635b04ed5ea6) by desbma)

### <!-- 02 -->🐛 Bug fixes

- ci: Windows zip generation ([f76b930](https://github.com/desbma/sacad/commit/f76b9301e27371e41e1c5ec772df77da386f0ee1) by desbma)

### <!-- 05 -->🧪 Testing

- Add tests for cover embedding ([5479b9e](https://github.com/desbma/sacad/commit/5479b9e6e1dd02fde3609566368245a127b58818) by desbma)
- Add tests for file walker ([0618fcc](https://github.com/desbma/sacad/commit/0618fcc1cbc41fa090b413f01a122cad07dbba9a) by desbma)

______________________________________________________________________

## 3.0.0.b6 - 2026-01-14

### <!-- 02 -->🐛 Bug fixes

- ci: Add missing mingw package, again ([a71bed0](https://github.com/desbma/sacad/commit/a71bed00d44039f6154ceb98ba1479d0f64a18e5) by desbma)
- sacad_r: Fix relative path handling ([0c889e6](https://github.com/desbma/sacad/commit/0c889e62dcbcf089ebc4d607d10dd5044e41d9e7) by desbma)

______________________________________________________________________

## 3.0.0.b5 - 2026-01-12

### <!-- 02 -->🐛 Bug fixes

- ci: Add missing mingw package ([a105431](https://github.com/desbma/sacad/commit/a10543121ac2c0dee7e46ad30ca7b994dcc2df70) by desbma)
- build: Use debloated forked blockhash ([cefe636](https://github.com/desbma/sacad/commit/cefe63602891a5fe479131466223825de6fbd548) by desbma)

______________________________________________________________________

## 3.0.0.b4 - 2026-01-12

### <!-- 05 -->🧪 Testing

- Add cover comparison unit tests ([ce197c3](https://github.com/desbma/sacad/commit/ce197c3a69cc69b2fc189effbe24356ec3335460) by desbma)
- Add Cache::get_or_set unit tests ([dee01a0](https://github.com/desbma/sacad/commit/dee01a0c91b6b36a29ab44ec56699018c79ae7fe) by desbma)
- Add tag unit tests ([ad99cbc](https://github.com/desbma/sacad/commit/ad99cbc82f9ca533d7f56dd3aceebf90fc485890) by desbma)

### <!-- 06 -->🚜 Refactor

- Remove ahash/dhash code superseded by blockhash ([e3defef](https://github.com/desbma/sacad/commit/e3defef42bac30516f016a68b883a099159c870f) by desbma)

### <!-- 09 -->🤖 Continuous integration

- Experimental windows binary generation on release ([272cce3](https://github.com/desbma/sacad/commit/272cce3296969e4b0f8c223b45092a5bb52a0a1c) by desbma)
