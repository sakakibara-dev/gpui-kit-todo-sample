# Third-Party Notices

This project's own source code is licensed under the MIT License (see `LICENSE`).
The following third-party materials are included or used.

## themes/molokai.json

- Obtained from: https://github.com/longbridge/gpui-kit/blob/main/themes/molokai.json
- Distributed by gpui-kit under the Apache License, Version 2.0
  - Copyright 2024 - 2026 Longbridge
  - License: https://github.com/longbridge/gpui-kit/blob/main/LICENSE-APACHE
  - https://www.apache.org/licenses/LICENSE-2.0
- Based on the Molokai color scheme by Tomas Restrepo
  - https://github.com/tomasr/molokai
  - Molokai is a Vim port of the Monokai theme for TextMate, copyright Wimer Hazenberg.
  - molokai.vim is licensed under the MIT License, Copyright (c) 2011 Tomas Restrepo.
    See https://github.com/tomasr/molokai/blob/master/LICENSE.md

This file is used as obtained from gpui-kit. The Apache-2.0 license applies to this file
and is not replaced by this project's MIT License.

## Dependencies (referenced via Cargo, not redistributed in this repository)

| Crate | License | Source |
| --- | --- | --- |
| gpui-kit (and gpui / gpui-component family) | Apache-2.0 (see each crate for details) | https://github.com/longbridge/gpui-kit |
| serde | MIT OR Apache-2.0 | https://github.com/serde-rs/serde |
| serde_json | MIT OR Apache-2.0 | https://github.com/serde-rs/json |

Transitive dependencies have their own licenses. Run `cargo install cargo-license`
and then `cargo license` to list them. If you distribute binaries, include the
notices required by those licenses.
