# TypeScript toolchain supply chain

TypeScript is a build-only dependency. The lockfile also includes optional binaries for other platforms; the complete reviewed inventory is `.github/approved-npm-packages.json`. npm installs the package matching the host. Source and integrity are recorded for every package.

| Package | Version | License | Registry source | Integrity |
| --- | --- | --- | --- | --- |
| `typescript` | 7.0.2 | Apache-2.0 | https://registry.npmjs.org/typescript/-/typescript-7.0.2.tgz | `sha512-8FYau96o3NKOhbjKi/qNvG/W5jhzxkbdm5sj9AbZ/5T5sWqn3hJgLfGx27sRKZWTvyzCP8dLRBTf5tBTSRVUNA==` |
| `@typescript/typescript-win32-x64` | 7.0.2 | Apache-2.0 | https://registry.npmjs.org/@typescript/typescript-win32-x64/-/typescript-win32-x64-7.0.2.tgz | `sha512-0BQ3HkAHHlKLSp1qRvf3SUhGpGsDuhB/jgFw75guyqbxJqEaS0Cw/VFO8i2nHglJUzQCRtMMR/IBAKE3ETMC4g==` |
| `@typescript/typescript-darwin-arm64` | 7.0.2 | Apache-2.0 | https://registry.npmjs.org/@typescript/typescript-darwin-arm64/-/typescript-darwin-arm64-7.0.2.tgz | `sha512-gowzar9MwS/aRWp6f3a4KUqzRjAZjOsmGNCM6LcTgXum+dBfgsBVMN+AgvOCCbguXyick6LJhpBszxMebJ8syA==` |
| `@typescript/typescript-darwin-x64` | 7.0.2 | Apache-2.0 | https://registry.npmjs.org/@typescript/typescript-darwin-x64/-/typescript-darwin-x64-7.0.2.tgz | `sha512-SZ9xZInqApNlNGc9s0W1VSsktYSOe9cFqNOIqmN1Gs8SmkjKZYFt017G4VwPxASInODuAdbTW7sXiFUf893RgA==` |
| `@typescript/typescript-linux-x64` | 7.0.2 | Apache-2.0 | https://registry.npmjs.org/@typescript/typescript-linux-x64/-/typescript-linux-x64-7.0.2.tgz | `sha512-EYdf2cNg7rgCWJnxCdJ+F3V39O8ihb37eHAu1LK8oAFizgTQbPOK7zHHXbPt8rX24COqODXeI3sIf0fCXG7H/A==` |

The project installs with `npm ci`; `.npmrc` disables lifecycle scripts and requires exact versions. CI validates the reviewed inventory before installing, runs `npm audit` and `npm audit signatures` on each runner, and never commits compiled JavaScript. Review any changes to the lockfile and approved inventory together. npm audits do not prove that packages or binaries are safe.
