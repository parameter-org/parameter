# @parameter-org/types

The types of [Parameter](https://github.com/parameter-org/parameter)'s `parameter` module, which every player gives a course: `useQuestion` and `useKeys`, the question elements `Choice`, `Option`, and `Input`, and what importing a stylesheet or a media file gives. The player implements the module, and this package only describes it, for an editor and for TypeScript. This file is the one description of the API.

It is versioned with the rest of Parameter: 0.1.0 is the module as Parameter 0.1 has it. A course written for `parameter = "0.1"` uses `@parameter-org/types` 0.1.

A course lists it in `tsconfig.json`, and `parameter init` sets that up:

```json
{ "compilerOptions": { "types": ["@parameter-org/types"] } }
```

A player lists it the same way, and checks its own `parameter` module against it.

## Installing

Until it is on npm, each version is a file on the repository's releases:

```sh
npm install --save-dev https://github.com/parameter-org/parameter/releases/download/v0.1.0/parameter-org-types-0.1.0.tgz
```

It is released with every version of Parameter, by the repository's release workflow.
