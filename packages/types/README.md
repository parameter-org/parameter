# @parameter-org/types

The types of [Parameter](https://github.com/parameter-org/parameter)'s Player API: the `parameter` module a lesson or a question imports, and what importing a stylesheet or a media file gives. This file is the one description of the API. Its major version is the Player API's: 5.0.0 is Player API 5.

A course lists it in `tsconfig.json`, and `parameter init` sets that up:

```json
{ "compilerOptions": { "types": ["@parameter-org/types"] } }
```

A player lists it the same way, and checks its own `parameter` module against it.

## Installing

Until it is on npm, each version is a file on the repository's releases:

```sh
npm install --save-dev https://github.com/parameter-org/parameter/releases/download/types-v5.0.0/parameter-org-types-5.0.0.tgz
```

## Releasing

Change `index.d.ts`, raise `version` in `package.json` (the major version only with a new Player API), then tag `types-v<version>` and push the tag. The `types` workflow packs this folder and attaches it to a release of that tag, and publishes it to npm when the repository has an `NPM_TOKEN`.
